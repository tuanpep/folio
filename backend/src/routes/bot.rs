use axum::extract::{Multipart, Path, Query, State};
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::auth::BotAuth;
use crate::cover::CoverTheme;
use crate::db::{self, NewPost, PostFilter, PostPatch};
use crate::error::AppError;
use crate::models::{BotCreatePost, BotListQuery, BotUpdatePost, CoverBody, Post};
use crate::routes::util::{
    blank, first_tag, image_json, parse_theme, read_image_upload, store_generated_cover,
    store_upload,
};
use crate::state::AppState;
use crate::textutil::normalize_tags;

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/posts", get(list_posts).post(create_post))
        .route(
            "/posts/{id}",
            get(get_post).patch(update_post).delete(delete_post),
        )
        .route("/media", post(upload_media))
        .route("/covers", post(generate_cover))
}

async fn list_posts(
    State(state): State<AppState>,
    _: BotAuth,
    Query(query): Query<BotListQuery>,
) -> Result<Json<serde_json::Value>, AppError> {
    let status = parse_status_filter(query.status)?;
    let (limit, offset) = page(query.limit, query.offset)?;
    let filter = PostFilter {
        published_only: false,
        status,
        tag: query.tag,
        limit: Some(limit),
        offset,
    };
    let total = db::count_filtered(&state.db, &filter).await?;
    let posts = db::list_posts(&state.db, &filter).await?;
    Ok(Json(serde_json::json!({
        "posts": posts,
        "limit": limit,
        "offset": offset,
        "total": total,
    })))
}

async fn get_post(
    State(state): State<AppState>,
    _: BotAuth,
    Path(id): Path<String>,
) -> Result<Json<Post>, AppError> {
    Ok(Json(require_post(&state, &id).await?))
}

async fn create_post(
    State(state): State<AppState>,
    _: BotAuth,
    Json(body): Json<BotCreatePost>,
) -> Result<(axum::http::StatusCode, Json<Post>), AppError> {
    let theme = parse_theme(body.theme.as_deref())?;
    let status = write_status(body.status.as_deref())?;
    let tags = normalize_tags(body.tags.as_deref().unwrap_or(&[])).map_err(AppError::bad)?;
    let mut cover = blank(body.cover_image_url.clone());
    if body.auto_cover {
        let generated = store_generated_cover(
            &state,
            &body.title,
            body.subtitle.as_deref(),
            first_tag(&tags),
            theme,
        )
        .await?;
        cover = Some(generated.url);
    }
    let post = db::insert_post(
        &state.db,
        NewPost {
            title: body.title,
            subtitle: body.subtitle,
            slug: body.slug,
            body_markdown: body.body_markdown.unwrap_or_default(),
            excerpt: body.excerpt,
            cover_image_url: cover,
            tags,
            theme: theme.as_str().to_string(),
            allow_empty_body: true,
        },
    )
    .await?;
    if status == "published" {
        db::mark_published(&state.db, &post.id).await?;
    }
    let post = db::get_post(&state.db, &post.id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok((axum::http::StatusCode::CREATED, Json(post)))
}

async fn update_post(
    State(state): State<AppState>,
    _: BotAuth,
    Path(id): Path<String>,
    Json(body): Json<BotUpdatePost>,
) -> Result<Json<Post>, AppError> {
    let existing = require_post(&state, &id).await?;
    let theme = match body
        .theme
        .as_deref()
        .map(str::trim)
        .filter(|theme| !theme.is_empty())
    {
        Some(theme) => Some(parse_theme(Some(theme))?.as_str().to_string()),
        None => None,
    };
    let mut post = db::update_post(
        &state.db,
        &existing.id,
        PostPatch {
            title: body.title,
            subtitle: body.subtitle.clone(),
            clear_subtitle: body
                .subtitle
                .as_deref()
                .is_some_and(|value| value.trim().is_empty()),
            slug: body.slug,
            body_markdown: body.body_markdown,
            excerpt: body.excerpt,
            cover_image_url: body.cover_image_url.clone(),
            clear_cover: body
                .cover_image_url
                .as_deref()
                .is_some_and(|value| value.trim().is_empty()),
            tags: body.tags,
            theme,
        },
    )
    .await?;
    if body.auto_cover {
        let theme = CoverTheme::parse(&post.theme).unwrap_or(CoverTheme::Ink);
        let generated = store_generated_cover(
            &state,
            &post.title,
            post.subtitle.as_deref(),
            first_tag(&post.tags),
            theme,
        )
        .await?;
        db::set_cover(&state.db, &post.id, &generated.url).await?;
        post = db::get_post(&state.db, &post.id)
            .await?
            .ok_or(AppError::NotFound)?;
    }
    if let Some(status) = body.status.as_deref() {
        let status = parse_patch_status(status)?;
        if status == "published" && post.status != "published" {
            db::mark_published(&state.db, &post.id).await?;
        } else if status == "draft" && post.status != "draft" {
            db::mark_draft(&state.db, &post.id).await?;
        }
        post = db::get_post(&state.db, &post.id)
            .await?
            .ok_or(AppError::NotFound)?;
    }
    Ok(Json(post))
}

async fn delete_post(
    State(state): State<AppState>,
    _: BotAuth,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    let post = require_post(&state, &id).await?;
    db::delete_post(&state.db, &post.id).await?;
    Ok(Json(serde_json::json!({ "deleted": post.id })))
}

async fn upload_media(
    State(state): State<AppState>,
    _: BotAuth,
    multipart: Multipart,
) -> Result<Json<serde_json::Value>, AppError> {
    let bytes = read_image_upload(multipart).await?;
    let image = store_upload(&state, &bytes).await?;
    Ok(Json(image_json(&state, &image)))
}

async fn generate_cover(
    State(state): State<AppState>,
    _: BotAuth,
    Json(body): Json<CoverBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let theme = parse_theme(body.theme.as_deref())?;
    let tag = blank(body.tag.clone()).or_else(|| {
        body.tags
            .as_ref()
            .and_then(|tags| tags.iter().find_map(|tag| blank(Some(tag.clone()))))
    });
    let image = store_generated_cover(
        &state,
        &body.title,
        body.subtitle.as_deref(),
        tag.as_deref(),
        theme,
    )
    .await?;
    Ok(Json(image_json(&state, &image)))
}

async fn require_post(state: &AppState, key: &str) -> Result<Post, AppError> {
    db::get_post_by_id_or_slug(&state.db, key)
        .await?
        .ok_or(AppError::NotFound)
}

fn page(limit: Option<i64>, offset: Option<i64>) -> Result<(i64, i64), AppError> {
    let offset = offset.unwrap_or(0);
    if offset < 0 {
        return Err(AppError::bad("offset must be zero or greater"));
    }
    let limit = match limit {
        None => 50,
        Some(limit) if (1..=100).contains(&limit) => limit,
        Some(_) => return Err(AppError::bad("limit must be between 1 and 100")),
    };
    Ok((limit, offset))
}

fn parse_status_filter(value: Option<String>) -> Result<Option<String>, AppError> {
    match value
        .as_deref()
        .map(str::trim)
        .filter(|value| !value.is_empty())
    {
        None => Ok(None),
        Some(status @ ("draft" | "published" | "scheduled")) => Ok(Some(status.to_string())),
        Some(_) => Err(AppError::bad(
            "status must be draft, published, or scheduled",
        )),
    }
}

fn write_status(value: Option<&str>) -> Result<&'static str, AppError> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None | Some("draft") => Ok("draft"),
        Some("published") => Ok("published"),
        Some(_) => Err(AppError::bad("status must be draft or published")),
    }
}

fn parse_patch_status(value: &str) -> Result<&'static str, AppError> {
    match value.trim() {
        "draft" => Ok("draft"),
        "published" => Ok("published"),
        _ => Err(AppError::bad("status must be draft or published")),
    }
}
