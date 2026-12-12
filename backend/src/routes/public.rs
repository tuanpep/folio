use axum::extract::{Path, State};
use axum::http::{header, StatusCode};
use axum::response::{IntoResponse, Response};
use axum::Json;

use crate::db::{self, PostFilter};
use crate::error::AppError;
use crate::media;
use crate::models::{HealthResponse, Post};
use crate::state::AppState;

pub async fn health(State(state): State<AppState>) -> Json<HealthResponse> {
    Json(HealthResponse {
        ok: true,
        site_name: state.config.site_name.clone(),
        site_url: state.config.site_url.clone(),
    })
}

pub async fn list_posts(
    State(state): State<AppState>,
) -> Result<Json<serde_json::Value>, AppError> {
    let posts = db::list_posts(
        &state.db,
        &PostFilter {
            published_only: true,
            status: None,
            tag: None,
            limit: None,
            offset: 0,
        },
    )
    .await?;
    Ok(Json(serde_json::json!({ "posts": posts })))
}

pub async fn get_post(
    State(state): State<AppState>,
    Path(slug): Path<String>,
) -> Result<Json<Post>, AppError> {
    let post = db::get_post_by_slug(&state.db, &slug)
        .await?
        .filter(|post| post.status == "published")
        .ok_or(AppError::NotFound)?;
    Ok(Json(post))
}

pub async fn list_tags(State(state): State<AppState>) -> Result<Json<serde_json::Value>, AppError> {
    let tags = db::list_published_tags(&state.db).await?;
    Ok(Json(serde_json::json!({ "tags": tags })))
}

pub async fn media(
    State(state): State<AppState>,
    Path(file): Path<String>,
) -> Result<Response, AppError> {
    let path = media::resolve_media_file(&state.config.media_dir, &file)?;
    let bytes = match tokio::fs::read(&path).await {
        Ok(bytes) => bytes,
        Err(err) if err.kind() == std::io::ErrorKind::NotFound => return Err(AppError::NotFound),
        Err(err) => return Err(err.into()),
    };
    let mime = mime_guess::from_path(&path)
        .first_or_octet_stream()
        .to_string();
    Ok((
        StatusCode::OK,
        [
            (header::CONTENT_TYPE, mime),
            (header::CACHE_CONTROL, "public, max-age=86400".into()),
        ],
        bytes,
    )
        .into_response())
}
