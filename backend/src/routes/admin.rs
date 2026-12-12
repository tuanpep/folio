use axum::extract::{Multipart, Path, State};
use axum::routing::{get, post};
use axum::{Json, Router};

use crate::auth::AdminAuth;
use crate::cover::CoverTheme;
use crate::db::{self, NewPost, PostFilter, PostPatch};
use crate::error::AppError;
use crate::models::{CoverBody, CreatePost, Post, UpdatePost};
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
        .route("/posts/{id}/publish", post(publish_post))
        .route("/posts/{id}/unpublish", post(unpublish_post))
        .route("/uploads", post(upload))
        .route("/covers", post(generate_cover))
}

async fn list_posts(
    State(state): State<AppState>,
    _: AdminAuth,
) -> Result<Json<serde_json::Value>, AppError> {
    let posts = db::list_posts(
        &state.db,
        &PostFilter {
            published_only: false,
            status: None,
            tag: None,
            limit: None,
            offset: 0,
        },
    )
    .await?;
    Ok(Json(serde_json::json!({ "posts": posts })))
}

async fn get_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
) -> Result<Json<Post>, AppError> {
    let post = db::get_post(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(post))
}

async fn create_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Json(body): Json<CreatePost>,
) -> Result<(axum::http::StatusCode, Json<Post>), AppError> {
    let theme = parse_theme(body.theme.as_deref())?;
    let tags = normalize_tags(&body.tags.clone().unwrap_or_default()).map_err(AppError::bad)?;
    let mut cover = blank(body.cover_image_url.clone());
    if cover.is_none() {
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
            body_markdown: body.body_markdown,
            excerpt: body.excerpt,
            cover_image_url: cover,
            tags,
            theme: theme.as_str().to_string(),
            allow_empty_body: false,
        },
    )
    .await?;
    Ok((axum::http::StatusCode::CREATED, Json(post)))
}

async fn update_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
    Json(body): Json<UpdatePost>,
) -> Result<Json<Post>, AppError> {
    let theme = match body
        .theme
        .as_deref()
        .map(str::trim)
        .filter(|theme| !theme.is_empty())
    {
        Some(theme) => Some(parse_theme(Some(theme))?.as_str().to_string()),
        None => None,
    };
    let post = db::update_post(&state.db, &id, patch_from_update(body, theme)).await?;
    Ok(Json(post))
}

async fn delete_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    db::delete_post(&state.db, &id).await?;
    Ok(Json(serde_json::json!({ "deleted": id })))
}

async fn publish_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
) -> Result<Json<Post>, AppError> {
    let post = db::get_post(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    if post.cover_image_url.is_none() {
        let theme = CoverTheme::parse(&post.theme).unwrap_or(CoverTheme::Ink);
        let generated = store_generated_cover(
            &state,
            &post.title,
            post.subtitle.as_deref(),
            first_tag(&post.tags),
            theme,
        )
        .await?;
        db::set_cover(&state.db, &id, &generated.url).await?;
    }
    if post.status != "published" {
        db::mark_published(&state.db, &id).await?;
    }
    let post = db::get_post(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(post))
}

async fn unpublish_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
) -> Result<Json<Post>, AppError> {
    db::mark_draft(&state.db, &id).await?;
    let post = db::get_post(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(post))
}

async fn upload(
    State(state): State<AppState>,
    _: AdminAuth,
    multipart: Multipart,
) -> Result<Json<serde_json::Value>, AppError> {
    let bytes = read_image_upload(multipart).await?;
    let image = store_upload(&state, &bytes).await?;
    Ok(Json(image_json(&state, &image)))
}

async fn generate_cover(
    State(state): State<AppState>,
    _: AdminAuth,
    Json(body): Json<CoverBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let theme = parse_theme(body.theme.as_deref())?;
    let tag = cover_tag(&body);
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

fn patch_from_update(body: UpdatePost, theme: Option<String>) -> PostPatch {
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
    }
}

fn cover_tag(body: &CoverBody) -> Option<String> {
    blank(body.tag.clone()).or_else(|| {
        body.tags
            .as_ref()
            .and_then(|tags| tags.iter().find_map(|tag| blank(Some(tag.clone()))))
    })
}
