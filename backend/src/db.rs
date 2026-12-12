use std::collections::HashMap;
use std::path::Path;
use std::str::FromStr;
use std::time::Duration;

use sqlx::sqlite::{SqliteConnectOptions, SqliteJournalMode, SqlitePoolOptions};
use sqlx::SqlitePool;
use uuid::Uuid;

use crate::clock::now_iso;
use crate::error::AppError;
use crate::models::{DeliveryAttempt, Post, SocialDelivery};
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

#[derive(Debug, sqlx::FromRow)]
struct SocialRow {
    id: String,
    post_id: String,
    post_title: String,
    post_slug: String,
    platform: String,
    copy: String,
    image_url: Option<String>,
    canonical_url: Option<String>,
    status: String,
    external_post_id: Option<String>,
    scheduled_at: Option<String>,
    published_at: Option<String>,
    last_error: Option<String>,
    attempt_count: i64,
    next_attempt_at: Option<String>,
    payload_json: Option<String>,
    created_at: String,
    updated_at: String,
}

#[derive(Debug, sqlx::FromRow)]
struct AttemptRow {
    id: String,
    social_post_id: String,
    attempted_at: String,
    mode: String,
    success: i64,
    request_payload: Option<String>,
    response_body: Option<String>,
    error: Option<String>,
    external_post_id: Option<String>,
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
    pub social_copy: Option<String>,
    pub clear_social_copy: bool,
}

const POST_COLUMNS: &str = "\
id, title, subtitle, slug, body_markdown, excerpt, cover_image_url, tags, status, theme, \
social_copy, published_at, scheduled_at, reading_time_minutes, created_at, updated_at";

const SOCIAL_SELECT: &str = "\
SELECT s.id, s.post_id, p.title AS post_title, p.slug AS post_slug, s.platform, s.copy, \
s.image_url, s.canonical_url, s.status, s.external_post_id, s.scheduled_at, s.published_at, \
s.last_error, s.attempt_count, s.next_attempt_at, s.payload_json, s.created_at, s.updated_at \
FROM social_posts s JOIN posts p ON p.id = s.post_id";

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
    let title = require_text("title", &draft.title, 180)?;
    let body = require_text("body", &draft.body_markdown, 200_000)?;
    let tags = normalize_tags(&draft.tags).map_err(AppError::bad)?;
    let now = now_iso();
    let slug = match draft
        .slug
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty())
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
        post.title = require_text("title", &title, 180)?;
    }
    if patch.clear_subtitle {
        post.subtitle = None;
    } else if let Some(subtitle) = patch.subtitle {
        post.subtitle = blank_to_none(Some(subtitle));
    }
    if let Some(body) = patch.body_markdown.as_deref() {
        post.body_markdown = require_text("body", body, 200_000)?;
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
    if patch.clear_social_copy {
        post.social_copy = None;
    } else if let Some(copy) = patch.social_copy {
        post.social_copy = blank_to_none(Some(copy));
    }
    if let Some(slug) = patch.slug {
        let slug = slugify(&slug);
        ensure_slug_available(pool, &slug, Some(&post.id)).await?;
        post.slug = slug;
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

pub async fn set_social_copy(pool: &SqlitePool, id: &str, copy: &str) -> Result<(), AppError> {
    let now = now_iso();
    sqlx::query("UPDATE posts SET social_copy = ?, updated_at = ? WHERE id = ?")
        .bind(copy)
        .bind(&now)
        .bind(id)
        .execute(pool)
        .await?;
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

pub async fn mark_scheduled(
    pool: &SqlitePool,
    id: &str,
    scheduled_at: &str,
) -> Result<(), AppError> {
    let now = now_iso();
    let result = sqlx::query(
        "UPDATE posts SET status = 'scheduled', scheduled_at = ?, published_at = NULL, updated_at = ? WHERE id = ?",
    )
    .bind(scheduled_at)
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
    sqlx::query("DELETE FROM social_posts WHERE post_id = ? AND status = 'queued'")
        .bind(id)
        .execute(pool)
        .await?;
    Ok(())
}

pub async fn publish_due_posts(pool: &SqlitePool, now: &str) -> Result<u32, AppError> {
    let ids: Vec<String> = sqlx::query_scalar(
        "SELECT id FROM posts WHERE status = 'scheduled' AND scheduled_at IS NOT NULL AND scheduled_at <= ?",
    )
    .bind(now)
    .fetch_all(pool)
    .await?;
    let mut count = 0;
    for id in ids {
        let result = sqlx::query(
            "UPDATE posts SET status = 'published', published_at = ?, updated_at = ? WHERE id = ? AND status = 'scheduled'",
        )
        .bind(now)
        .bind(now)
        .bind(&id)
        .execute(pool)
        .await?;
        count += result.rows_affected() as u32;
    }
    Ok(count)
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

pub async fn list_posts(pool: &SqlitePool, published_only: bool) -> Result<Vec<Post>, AppError> {
    let sql = if published_only {
        format!("SELECT {POST_COLUMNS} FROM posts WHERE status = 'published' ORDER BY published_at DESC, created_at DESC")
    } else {
        format!("SELECT {POST_COLUMNS} FROM posts ORDER BY updated_at DESC")
    };
    let rows = sqlx::query_as::<_, PostRow>(&sql).fetch_all(pool).await?;
    rows.into_iter().map(post_from_row).collect()
}

pub async fn count_posts(pool: &SqlitePool) -> Result<i64, AppError> {
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM posts")
        .fetch_one(pool)
        .await?;
    Ok(count)
}

pub struct QueuedSocial {
    pub post_id: String,
    pub copy: String,
    pub image_url: Option<String>,
    pub canonical_url: String,
    pub scheduled_at: Option<String>,
}

pub async fn queue_social(pool: &SqlitePool, queued: QueuedSocial) -> Result<String, AppError> {
    let now = now_iso();
    let id = Uuid::new_v4().to_string();
    let stored: String = sqlx::query_scalar(
        "INSERT INTO social_posts (id, post_id, platform, copy, image_url, canonical_url, status, external_post_id, scheduled_at, published_at, last_error, attempt_count, next_attempt_at, payload_json, created_at, updated_at) \
         VALUES (?, ?, 'facebook', ?, ?, ?, 'queued', NULL, ?, NULL, NULL, 0, NULL, NULL, ?, ?) \
         ON CONFLICT(post_id, platform) DO UPDATE SET \
            copy = excluded.copy, \
            image_url = excluded.image_url, \
            canonical_url = excluded.canonical_url, \
            status = 'queued', \
            external_post_id = NULL, \
            scheduled_at = excluded.scheduled_at, \
            published_at = NULL, \
            last_error = NULL, \
            attempt_count = 0, \
            next_attempt_at = NULL, \
            payload_json = NULL, \
            updated_at = excluded.updated_at \
         RETURNING id",
    )
    .bind(&id)
    .bind(&queued.post_id)
    .bind(&queued.copy)
    .bind(&queued.image_url)
    .bind(&queued.canonical_url)
    .bind(&queued.scheduled_at)
    .bind(&now)
    .bind(&now)
    .fetch_one(pool)
    .await?;
    Ok(stored)
}

pub async fn requeue_social(pool: &SqlitePool, id: &str) -> Result<(), AppError> {
    let now = now_iso();
    let result = sqlx::query(
        "UPDATE social_posts SET status = 'queued', next_attempt_at = NULL, last_error = NULL, attempt_count = 0, updated_at = ? WHERE id = ? AND status IN ('failed', 'dry_run')",
    )
    .bind(&now)
    .bind(id)
    .execute(pool)
    .await?;
    if result.rows_affected() == 0 {
        let status: Option<String> =
            sqlx::query_scalar("SELECT status FROM social_posts WHERE id = ?")
                .bind(id)
                .fetch_optional(pool)
                .await?;
        return match status.as_deref() {
            None => Err(AppError::NotFound),
            Some("published") => Err(AppError::bad("this delivery was already published")),
            Some("queued" | "processing") => Ok(()),
            Some(other) => Err(AppError::bad(format!("cannot retry a {other} delivery"))),
        };
    }
    Ok(())
}

pub async fn due_social_ids(pool: &SqlitePool, now: &str) -> Result<Vec<String>, AppError> {
    let ids = sqlx::query_scalar(
        "SELECT id FROM social_posts WHERE status = 'queued' AND (scheduled_at IS NULL OR scheduled_at <= ?) AND (next_attempt_at IS NULL OR next_attempt_at <= ?) ORDER BY created_at ASC",
    )
    .bind(now)
    .bind(now)
    .fetch_all(pool)
    .await?;
    Ok(ids)
}

pub async fn claim_social(pool: &SqlitePool, id: &str, now: &str) -> Result<bool, AppError> {
    let result = sqlx::query(
        "UPDATE social_posts SET status = 'processing', updated_at = ? WHERE id = ? AND status = 'queued'",
    )
    .bind(now)
    .bind(id)
    .execute(pool)
    .await?;
    Ok(result.rows_affected() == 1)
}

pub async fn release_stuck(pool: &SqlitePool, cutoff: &str) -> Result<(), AppError> {
    sqlx::query(
        "UPDATE social_posts SET status = 'queued' WHERE status = 'processing' AND updated_at <= ?",
    )
    .bind(cutoff)
    .execute(pool)
    .await?;
    Ok(())
}

pub struct DeliveryWrite {
    pub status: String,
    pub external_id: Option<String>,
    pub payload_json: Option<String>,
    pub last_error: Option<String>,
    pub next_attempt_at: Option<String>,
    pub published_at: Option<String>,
    pub mode: String,
    pub success: bool,
    pub response_body: Option<String>,
}

pub async fn finish_attempt(
    pool: &SqlitePool,
    social_id: &str,
    write: DeliveryWrite,
) -> Result<(), AppError> {
    let now = now_iso();
    sqlx::query(
        "UPDATE social_posts SET status = ?, external_post_id = COALESCE(?, external_post_id), payload_json = COALESCE(?, payload_json), last_error = ?, next_attempt_at = ?, published_at = COALESCE(?, published_at), attempt_count = attempt_count + 1, updated_at = ? WHERE id = ?",
    )
    .bind(&write.status)
    .bind(&write.external_id)
    .bind(&write.payload_json)
    .bind(&write.last_error)
    .bind(&write.next_attempt_at)
    .bind(&write.published_at)
    .bind(&now)
    .bind(social_id)
    .execute(pool)
    .await?;
    sqlx::query(
        "INSERT INTO delivery_attempts (id, social_post_id, attempted_at, mode, success, request_payload, response_body, error, external_post_id) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(social_id)
    .bind(&now)
    .bind(&write.mode)
    .bind(if write.success { 1 } else { 0 })
    .bind(&write.payload_json)
    .bind(&write.response_body)
    .bind(&write.last_error)
    .bind(&write.external_id)
    .execute(pool)
    .await?;
    Ok(())
}

pub async fn list_social(pool: &SqlitePool) -> Result<Vec<SocialDelivery>, AppError> {
    let rows =
        sqlx::query_as::<_, SocialRow>(&format!("{SOCIAL_SELECT} ORDER BY s.updated_at DESC"))
            .fetch_all(pool)
            .await?;
    attach_attempts(pool, rows).await
}

pub async fn social_for_post(
    pool: &SqlitePool,
    post_id: &str,
) -> Result<Option<SocialDelivery>, AppError> {
    let row = sqlx::query_as::<_, SocialRow>(&format!(
        "{SOCIAL_SELECT} WHERE s.post_id = ? AND s.platform = 'facebook'"
    ))
    .bind(post_id)
    .fetch_optional(pool)
    .await?;
    match row {
        Some(row) => {
            let mut items = attach_attempts(pool, vec![row]).await?;
            Ok(items.pop())
        }
        None => Ok(None),
    }
}

pub async fn get_social(pool: &SqlitePool, id: &str) -> Result<Option<SocialDelivery>, AppError> {
    let row = sqlx::query_as::<_, SocialRow>(&format!("{SOCIAL_SELECT} WHERE s.id = ?"))
        .bind(id)
        .fetch_optional(pool)
        .await?;
    match row {
        Some(row) => {
            let mut items = attach_attempts(pool, vec![row]).await?;
            Ok(items.pop())
        }
        None => Ok(None),
    }
}

pub async fn social_map(pool: &SqlitePool) -> Result<HashMap<String, SocialDelivery>, AppError> {
    let deliveries = list_social(pool).await?;
    let mut map = HashMap::new();
    for delivery in deliveries {
        map.insert(delivery.post_id.clone(), delivery);
    }
    Ok(map)
}

async fn attach_attempts(
    pool: &SqlitePool,
    rows: Vec<SocialRow>,
) -> Result<Vec<SocialDelivery>, AppError> {
    if rows.is_empty() {
        return Ok(Vec::new());
    }
    let attempts = sqlx::query_as::<_, AttemptRow>(
        "SELECT id, social_post_id, attempted_at, mode, success, request_payload, response_body, error, external_post_id FROM delivery_attempts ORDER BY attempted_at ASC",
    )
    .fetch_all(pool)
    .await?;
    let mut grouped: HashMap<String, Vec<DeliveryAttempt>> = HashMap::new();
    for attempt in attempts {
        grouped
            .entry(attempt.social_post_id.clone())
            .or_default()
            .push(attempt_from_row(attempt)?);
    }
    rows.into_iter()
        .map(|row| {
            let mut delivery = social_from_row(row)?;
            delivery.attempts = grouped.remove(&delivery.id).unwrap_or_default();
            Ok(delivery)
        })
        .collect()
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

fn require_text(field: &str, value: &str, max_chars: usize) -> Result<String, AppError> {
    let value = value.trim();
    if value.is_empty() {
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

fn social_from_row(row: SocialRow) -> Result<SocialDelivery, AppError> {
    Ok(SocialDelivery {
        id: row.id,
        post_id: row.post_id,
        post_title: row.post_title,
        post_slug: row.post_slug,
        platform: row.platform,
        copy: row.copy,
        image_url: row.image_url,
        canonical_url: row.canonical_url,
        status: row.status,
        external_post_id: row.external_post_id,
        scheduled_at: row.scheduled_at,
        published_at: row.published_at,
        last_error: row.last_error,
        attempt_count: row.attempt_count,
        next_attempt_at: row.next_attempt_at,
        payload: parse_json(row.payload_json),
        created_at: row.created_at,
        updated_at: row.updated_at,
        attempts: Vec::new(),
    })
}

fn attempt_from_row(row: AttemptRow) -> Result<DeliveryAttempt, AppError> {
    Ok(DeliveryAttempt {
        id: row.id,
        social_post_id: row.social_post_id,
        attempted_at: row.attempted_at,
        mode: row.mode,
        success: row.success != 0,
        request_payload: parse_json(row.request_payload),
        response_body: row.response_body,
        error: row.error,
        external_post_id: row.external_post_id,
    })
}

fn parse_json(value: Option<String>) -> Option<serde_json::Value> {
    value.and_then(|raw| serde_json::from_str(&raw).ok())
}
