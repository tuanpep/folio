use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::clock::now_iso;
use crate::error::AppError;
use crate::models::{Post, TagCount};
use crate::textutil::{make_excerpt, normalize_tags, reading_minutes, slugify};

#[derive(Debug, sqlx::FromRow)]
struct PostRow {
    id: String,
    title: String,
    subtitle: Option<String>,
    slug: String,
    body_markdown: String,
    excerpt: String,
    cover_image_url: Option<String>,
    tags: String,
    status: String,
    theme: String,
    social_copy: Option<String>,
    published_at: Option<String>,
    scheduled_at: Option<String>,
    reading_time_minutes: i64,
    created_at: String,
    updated_at: String,
}

pub struct NewPost {
    pub title: String,
    pub subtitle: Option<String>,
    pub slug: Option<String>,
    pub body_markdown: String,
    pub excerpt: Option<String>,
    pub cover_image_url: Option<String>,
    pub tags: Vec<String>,
    pub theme: String,
    pub allow_empty_body: bool,
}

pub struct PostPatch {
    pub title: Option<String>,
    pub subtitle: Option<String>,
    pub clear_subtitle: bool,
    pub slug: Option<String>,
    pub body_markdown: Option<String>,
    pub excerpt: Option<String>,
    pub cover_image_url: Option<String>,
    pub clear_cover: bool,
    pub tags: Option<Vec<String>>,
    pub theme: Option<String>,
}

#[derive(Debug, Clone)]
pub struct PostFilter {
    pub published_only: bool,
    pub status: Option<String>,
    pub tag: Option<String>,
    /// `None` means no limit (SQLite `LIMIT -1`).
    pub limit: Option<i64>,
    pub offset: i64,
}

const POST_COLUMNS: &str = "\
id, title, subtitle, slug, body_markdown, excerpt, cover_image_url, tags, status, theme, \
social_copy, published_at, scheduled_at, reading_time_minutes, created_at, updated_at";

const FILTER_WHERE: &str = "\
WHERE (? = 0 OR status = 'published') \
AND (? IS NULL OR status = ?) \
AND (? IS NULL OR EXISTS ( \
    SELECT 1 FROM json_each(posts.tags) AS je WHERE lower(je.value) = lower(?) \
))";

pub async fn connect(database_url: &str) -> Result<SqlitePool, AppError> {
    if let Some(path) = sqlite_file_path(database_url) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
    }
    let options = SqliteConnectOptions::from_str(database_url)
        .map_err(|err| AppError::internal(err.to_string()))?
        .create_if_missing(true)
        .foreign_keys(true)
        .journal_mode(SqliteJournalMode::Wal)
        .busy_timeout(Duration::from_secs(5));
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(options)
        .await?;
    Ok(pool)
}

/// Applies embedded migrations.
///
/// `001_init.sql` is the production schema: `posts` (and the legacy social
/// tables it also creates). Do not edit a migration that has already shipped.
/// sqlx rejects checksum changes, which would stop an existing `/data/blog.db`
/// from booting. New code does not read or write the social tables, so leftover
/// rows are ignored and a database that still has them keeps working.
pub async fn migrate(pool: &SqlitePool) -> Result<(), AppError> {
    sqlx::migrate!("./migrations")
        .run(pool)
        .await
        .map_err(|err| AppError::internal(err.to_string()))
}

fn sqlite_file_path(url: &str) -> Option<&Path> {
    let rest = url.strip_prefix("sqlite://")?;
    let path = rest.split('?').next().unwrap_or(rest);
    if path.is_empty() || path == ":memory:" {
        None
    } else {
        Some(Path::new(path))
    }
}

pub async fn insert_post(pool: &SqlitePool, draft: NewPost) -> Result<Post, AppError> {
    let title = require_text("title", &draft.title, 180, true)?;
    let body = require_text(
        "body",
        &draft.body_markdown,
        200_000,
        !draft.allow_empty_body,
    )?;
    let tags = normalize_tags(&draft.tags).map_err(AppError::bad)?;
    let now = now_iso();
    let slug = match draft
        .slug
        .as_deref()
        .map(str::trim)
        .filter(|slug| !slug.is_empty())
    {
        Some(slug) => {
            let slug = slugify(slug);
            ensure_slug_available(pool, &slug, None).await?;
            slug
        }
        None => allocate_slug(pool, &slugify(&title), None).await?,
    };
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO posts (id, title, subtitle, slug, body_markdown, excerpt, cover_image_url, tags, status, theme, social_copy, published_at, scheduled_at, reading_time_minutes, created_at, updated_at) VALUES (?, ?, ?, ?, ?, ?, ?, ?, 'draft', ?, NULL, NULL, NULL, ?, ?, ?)",
    )
    .bind(&id)
    .bind(&title)
    .bind(blank_to_none(draft.subtitle))
    .bind(&slug)
    .bind(&body)
    .bind(make_excerpt(&body, draft.excerpt.as_deref()))
    .bind(blank_to_none(draft.cover_image_url))
    .bind(serde_json::to_string(&tags).map_err(|err| AppError::internal(err.to_string()))?)
    .bind(&draft.theme)
    .bind(reading_minutes(&body))
    .bind(&now)
    .bind(&now)
    .execute(pool)
    .await?;
    get_post(pool, &id).await?.ok_or(AppError::NotFound)
}

pub async fn update_post(pool: &SqlitePool, id: &str, patch: PostPatch) -> Result<Post, AppError> {
    let mut post = get_post(pool, id).await?.ok_or(AppError::NotFound)?;
    if let Some(title) = patch.title {
        post.title = require_text("title", &title, 180, true)?;
    }
    if patch.clear_subtitle {
        post.subtitle = None;
    } else if let Some(subtitle) = patch.subtitle {
        post.subtitle = blank_to_none(Some(subtitle));
    }
    if let Some(body) = patch.body_markdown.as_deref() {
        post.body_markdown = require_text("body", body, 200_000, false)?;
    }
    if let Some(excerpt) = patch.excerpt.as_deref() {
        post.excerpt = make_excerpt(&post.body_markdown, Some(excerpt));
    } else if patch.body_markdown.is_some() {
        post.excerpt = make_excerpt(&post.body_markdown, None);
    }
    if patch.clear_cover {
        post.cover_image_url = None;
    } else if let Some(cover) = patch.cover_image_url {
        post.cover_image_url = blank_to_none(Some(cover));
    }
    if let Some(tags) = patch.tags {
        post.tags = normalize_tags(&tags).map_err(AppError::bad)?;
    }
    if let Some(theme) = patch.theme {
        post.theme = theme;
    }
    post.reading_time_minutes = reading_minutes(&post.body_markdown);
    post.updated_at = now_iso();
    sqlx::query(
        "UPDATE posts SET title = ?, subtitle = ?, slug = ?, body_markdown = ?, excerpt = ?, cover_image_url = ?, tags = ?, theme = ?, social_copy = ?, reading_time_minutes = ?, updated_at = ? WHERE id = ?",
    )
    .bind(&post.title)
    .bind(&post.subtitle)
    .bind(&post.slug)
    .bind(&post.body_markdown)
    .bind(&post.excerpt)
    .bind(&post.cover_image_url)
    .bind(serde_json::to_string(&post.tags).map_err(|err| AppError::internal(err.to_string()))?)
    .bind(&post.theme)
    .bind(&post.social_copy)
    .bind(post.reading_time_minutes)
    .bind(&post.updated_at)
    .bind(&post.id)
    .execute(pool)
    .await?;
    Ok(post)
}

pub async fn set_cover(pool: &SqlitePool, id: &str, url: &str) -> Result<(), AppError> {
    let now = now_iso();
    let result = sqlx::query("UPDATE posts SET cover_image_url = ?, updated_at = ? WHERE id = ?")
        .bind(url)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn mark_published(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let now = now_iso();
    let result = sqlx::query(
        "UPDATE posts SET status = 'published', published_at = ?, scheduled_at = NULL, updated_at = ? WHERE id = ?",
    )
    .bind(&now)
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn mark_draft(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let now = now_iso();
    let result = sqlx::query(
        "UPDATE posts SET status = 'draft', published_at = NULL, scheduled_at = NULL, updated_at = ? WHERE id = ?",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn delete_post(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let result = sqlx::query("DELETE FROM posts WHERE id = ?")
        .bind(id)
        .execute(pool)
        .await?;
    if result.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

pub async fn get_post(pool: &SqlitePool, id: &str) -> Result<Option<Post>, AppError> {
    let row =
        sqlx::query_as::<_, PostRow>(&format!("SELECT {POST_COLUMNS} FROM posts WHERE id = ?"))
            .bind(id)
            .fetch_optional(pool)
            .await?;
    row.map(post_from_row).transpose()
}

pub async fn get_post_by_slug(pool: &SqlitePool, slug: &str) -> Result<Option<Post>, AppError> {
    let row =
        sqlx::query_as::<_, PostRow>(&format!("SELECT {POST_COLUMNS} FROM posts WHERE slug = ?"))
            .bind(slug)
            .fetch_optional(pool)
            .await?;
    row.map(post_from_row).transpose()
}

pub async fn get_post_by_id_or_slug(
    pool: &SqlitePool,
    key: &str,
) -> Result<Option<Post>, AppError> {
    if let Some(post) = get_post(pool, key).await? {
        return Ok(Some(post));
    }
    get_post_by_slug(pool, key).await
}

pub async fn list_posts(pool: &SqlitePool, filter: &PostFilter) -> Result<Vec<Post>, AppError> {
    if filter.offset < 0 {
        return Err(AppError::bad("offset must be zero or greater"));
    }
    let status = normalize_filter(filter.status.as_deref());
    let tag = normalize_filter(filter.tag.as_deref());
    let published_only = i64::from(filter.published_only);
    let limit = filter.limit.unwrap_or(-1);
    let sql = format!(
        "SELECT {POST_COLUMNS} FROM posts {FILTER_WHERE} \
         ORDER BY CASE WHEN ? = 1 THEN COALESCE(published_at, updated_at) ELSE updated_at END DESC, created_at DESC \
         LIMIT ? OFFSET ?"
    );
    let rows = sqlx::query_as::<_, PostRow>(&sql)
        .bind(published_only)
        .bind(&status)
        .bind(&status)
        .bind(&tag)
        .bind(&tag)
        .bind(published_only)
        .bind(limit)
        .bind(filter.offset)
        .fetch_all(pool)
        .await?;
    rows.into_iter().map(post_from_row).collect()
}

pub async fn count_filtered(pool: &SqlitePool, filter: &PostFilter) -> Result<i64, AppError> {
    let status = normalize_filter(filter.status.as_deref());
    let tag = normalize_filter(filter.tag.as_deref());
    let published_only = i64::from(filter.published_only);
    let sql = format!("SELECT COUNT(*) FROM posts {FILTER_WHERE}");
    let count: i64 = sqlx::query_scalar(&sql)
        .bind(published_only)
        .bind(&status)
        .bind(&status)
        .bind(&tag)
        .bind(&tag)
        .fetch_one(pool)
        .await?;
    Ok(count)
}

pub async fn count_posts(pool: &SqlitePool) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts")
        .fetch_one(pool)
        .await?;
    Ok(count)
}

pub async fn list_published_tags(pool: &SqlitePool) -> Result<Vec<TagCount>, AppError> {
    let rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT MIN(je.value), COUNT(*) \
         FROM posts, json_each(posts.tags) AS je \
         WHERE posts.status = 'published' \
         GROUP BY lower(je.value) \
         ORDER BY COUNT(*) DESC, MIN(je.value) COLLATE NOCASE ASC",
    )
    .fetch_all(pool)
    .await?;
    Ok(rows
        .into_iter()
        .map(|(name, count)| TagCount { name, count })
        .collect())
}

async fn allocate_slug(
    pool: &SqlitePool,
    base: &str,
    exclude: Option<&str>,
) -> Result<String, AppError> {
    let mut candidate = base.to_string();
    for n in 2..60 {
        let existing: Option<String> = sqlx::query_scalar("SELECT id FROM posts WHERE slug = ?")
            .bind(&candidate)
            .fetch_optional(pool)
            .await?;
        match existing {
            None => return Ok(candidate),
            Some(id) if exclude == Some(id.as_str()) => return Ok(candidate),
            Some(_) => candidate = format!("{base}-{n}"),
        }
    }
    Err(AppError::bad("could not allocate a unique slug"))
}

async fn ensure_slug_available(
    pool: &SqlitePool,
    slug: &str,
    exclude: Option<&str>,
) -> Result<(), AppError> {
    let existing: Option<String> = sqlx::query_scalar("SELECT id FROM posts WHERE slug = ?")
        .bind(slug)
        .fetch_optional(pool)
        .await?;
    match existing {
        Some(id) if exclude != Some(id.as_str()) => {
            Err(AppError::bad(format!("slug '{slug}' is already in use")))
        }
        _ => Ok(()),
    }
}

fn require_text(
    field: &str,
    value: &str,
    max_chars: usize,
    required: bool,
) -> Result<String, AppError> {
    let value = value.trim();
    if required && value.is_empty() {
        return Err(AppError::bad(format!("{field} is required")));
    }
    if value.chars().count() > max_chars {
        return Err(AppError::bad(format!("{field} is too long")));
    }
    Ok(value.to_string())
}

fn blank_to_none(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn normalize_filter(value: Option<&str>) -> Option<String> {
    value
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(str::to_string)
}

fn post_from_row(row: PostRow) -> Result<Post, AppError> {
    let tags = serde_json::from_str(&row.tags).unwrap_or_else(|_| Vec::new());
    Ok(Post {
        id: row.id,
        title: row.title,
        subtitle: row.subtitle,
        slug: row.slug,
        body_markdown: row.body_markdown,
        excerpt: row.excerpt,
        cover_image_url: row.cover_image_url,
        tags,
        status: row.status,
        theme: row.theme,
        social_copy: row.social_copy,
        published_at: row.published_at,
        scheduled_at: row.scheduled_at,
        reading_time_minutes: row.reading_time_minutes,
        created_at: row.created_at,
        updated_at: row.updated_at,
    })
}
