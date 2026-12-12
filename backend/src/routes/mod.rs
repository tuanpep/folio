mod admin;
mod bot;
mod public;
mod util;

use axum::extract::DefaultBodyLimit;
use axum::http::{header, Method, StatusCode};
use axum::routing::get;
use axum::{Json, Router};
use serde_json::json;
use tower_http::cors::{AllowOrigin, CorsLayer};

use crate::state::AppState;

pub fn router(state: AppState) -> Router {
    let cors = CorsLayer::new()
        .allow_origin(AllowOrigin::list([
            "http://localhost:3000".parse().unwrap(),
            "http://127.0.0.1:3000".parse().unwrap(),
        ]))
        .allow_methods([
            Method::GET,
            Method::POST,
            Method::PATCH,
            Method::DELETE,
            Method::OPTIONS,
        ])
        .allow_headers([header::CONTENT_TYPE, header::AUTHORIZATION, header::ACCEPT]);

    Router::new()
        .route("/health", get(public::health))
        .route("/api/health", get(public::health))
        .route("/api/posts", get(public::list_posts))
        .route("/api/posts/{slug}", get(public::get_post))
        .route("/api/tags", get(public::list_tags))
        .route("/media/{file}", get(public::media))
        .nest("/api/admin", admin::router())
        .nest("/api/bot", bot::router())
        .fallback(not_found)
        .layer(DefaultBodyLimit::max(12 * 1024 * 1024))
        .layer(cors)
        .with_state(state)
}

async fn not_found() -> (StatusCode, Json<serde_json::Value>) {
    (StatusCode::NOT_FOUND, Json(json!({ "error": "not found" })))
}
