use std::time::Duration;

use crate::config::AppConfig;
use crate::routes::router;
use crate::state::AppState;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use chrono::{Duration as ChronoDuration, Utc};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

async fn setup() -> (axum::Router, AppState) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    // Keep the temp dir alive for the app by leaking it. Tests are short-lived.
    std::mem::forget(dir);
    let state = AppState::new(AppConfig::test(&path)).await.unwrap();
    let app = router(state.clone());
    (app, state)
}

async fn send(app: &axum::Router, request: Request<Body>) -> (StatusCode, Value) {
    let response = app.clone().oneshot(request).await.unwrap();
    let status = response.status();
    let bytes = response.into_body().collect().await.unwrap().to_bytes();
    let json = if bytes.is_empty() {
        Value::Null
    } else {
        serde_json::from_slice(&bytes).unwrap_or(Value::Null)
    };
    (status, json)
}

fn post_json(uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method("POST")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap()
}

fn patch_json(uri: &str, body: Value) -> Request<Body> {
    Request::builder()
        .method("PATCH")
        .uri(uri)
        .header("content-type", "application/json")
        .body(Body::from(serde_json::to_vec(&body).unwrap()))
        .unwrap()
}

fn get(uri: &str) -> Request<Body> {
    Request::builder().uri(uri).body(Body::empty()).unwrap()
}

fn delete(uri: &str) -> Request<Body> {
    Request::builder()
        .method("DELETE")
        .uri(uri)
        .body(Body::empty())
        .unwrap()
}

fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (width, height)
}

#[tokio::test]
async fn post_crud_cover_enhance_and_dry_run_publish() {
    let (app, _state) = setup().await;
    let (status, health) = send(&app, get("/api/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["facebook_mode"], "dry_run");
    assert_eq!(health["ai_configured"], false);

    let (status, created) = send(
        &app,
        post_json(
            "/api/admin/posts",
            json!({
                "title": "Shipping a Rust API",
                "subtitle": "SQLite and a dry run",
                "body_markdown": "Opening sentence about shipping APIs. Another sentence follows.\n\n- Migrations run on startup\n- Tests cover dry-run\n",
                "tags": ["Rust", "SQLite"],
                "theme": "ocean"
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_str().unwrap().to_string();
    let slug = created["slug"].as_str().unwrap().to_string();
    let cover = created["cover_image_url"].as_str().unwrap().to_string();
    assert_eq!(created["status"], "draft");
    assert_eq!(created["theme"], "ocean");
    assert!(created["reading_time_minutes"].as_i64().unwrap() >= 1);

    let media = app.clone().oneshot(get(&cover)).await.unwrap();
    assert_eq!(media.status(), StatusCode::OK);
    let bytes = media.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(png_size(&bytes), (1200, 630));

    let (status, public_list) = send(&app, get("/api/posts")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(public_list["posts"].as_array().unwrap().is_empty());

    let (status, enhanced) = send(
        &app,
        post_json(
            "/api/admin/enhance",
            json!({
                "title": "Shipping a Rust API",
                "subtitle": "SQLite and a dry run",
                "body_markdown": "Opening sentence about shipping APIs.\n\n- Migrations run on startup\n",
                "tags": ["Rust"],
                "canonical_url": format!("http://localhost:3000/posts/{slug}")
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(enhanced["source"], "deterministic");
    let copy = enhanced["full_text"].as_str().unwrap().to_string();
    assert!(copy.contains("Key takeaway:"));
    assert!(copy.contains(&format!("http://localhost:3000/posts/{slug}")));
    assert!(copy.contains("#Rust"));

    let (status, image) = send(
        &app,
        post_json(
            "/api/admin/images/generate",
            json!({
                "title": "Shipping a Rust API",
                "subtitle": "Fallback card",
                "theme": "forest",
                "tag": "Rust"
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(image["source"], "builtin");
    assert!(image["fallback_reason"]
        .as_str()
        .unwrap()
        .contains("OPENAI_API_KEY"));
    assert_eq!(image["width"], 1200);

    let (status, published) = send(
        &app,
        post_json(
            &format!("/api/admin/posts/{id}/publish"),
            json!({
                "when": "now",
                "social_copy": copy,
                "publish_to_facebook": true
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(published["status"], "published");
    assert_eq!(published["social"]["status"], "dry_run");
    let payload_url = published["social"]["payload"]["url"].as_str().unwrap();
    assert_eq!(
        payload_url,
        "https://graph.facebook.com/v21.0/{page_id}/photos"
    );
    assert_eq!(published["social"]["payload"]["dry_run"], true);
    assert!(published["social"]["payload"]["fields"]
        .get("access_token")
        .is_none());
    assert!(published["social"]["attempts"].as_array().unwrap().len() == 1);
    let social_id = published["social"]["id"].as_str().unwrap().to_string();

    let (status, listed) = send(&app, get("/api/posts")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["posts"].as_array().unwrap().len(), 1);
    let (status, detail) = send(&app, get(&format!("/api/posts/{slug}"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["title"], "Shipping a Rust API");

    let (status, _) = send(&app, get("/api/posts/missing")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, updated) = send(
        &app,
        patch_json(
            &format!("/api/admin/posts/{id}"),
            json!({ "title": "Shipping a Rust API, revised" }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(updated["title"], "Shipping a Rust API, revised");
    assert_eq!(updated["slug"], slug);

    let (status, retried) = send(
        &app,
        post_json(&format!("/api/admin/social/{social_id}/retry"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(retried["status"], "dry_run");
    assert_eq!(retried["attempts"].as_array().unwrap().len(), 2);

    let future = (Utc::now() + ChronoDuration::hours(2)).to_rfc3339();
    let (status, second) = send(
        &app,
        post_json(
            "/api/admin/posts",
            json!({
                "title": "Later",
                "body_markdown": "This one waits.",
                "tags": ["Notes"]
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let second_id = second["id"].as_str().unwrap();
    let (status, scheduled) = send(
        &app,
        post_json(
            &format!("/api/admin/posts/{second_id}/publish"),
            json!({
                "when": "schedule",
                "scheduled_at": future,
                "social_copy": "See you later.\n\nhttp://localhost:3000/posts/later",
                "publish_to_facebook": true
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(scheduled["status"], "scheduled");
    assert_eq!(scheduled["social"]["status"], "queued");

    let (status, bad_schedule) = send(
        &app,
        post_json(
            &format!("/api/admin/posts/{second_id}/publish"),
            json!({
                "when": "schedule",
                "scheduled_at": "2000-01-01T00:00:00Z",
                "publish_to_facebook": false
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);

    let (status, unknown_theme) = send(
        &app,
        post_json(
            "/api/admin/posts",
            json!({
                "title": "Nope",
                "body_markdown": "Bad theme",
                "theme": "neon"
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    assert!(unknown_theme["error"].as_str().unwrap().contains("theme"));

    let (status, _) = send(&app, delete(&format!("/api/admin/posts/{id}"))).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(&app, get(&format!("/api/admin/posts/{id}"))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, listed) = send(&app, get("/api/posts")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(listed["posts"].as_array().unwrap().is_empty());
    let _ = bad_schedule;
}

#[tokio::test]
async fn admin_token_gates_writes() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    std::mem::forget(dir);
    let mut config = AppConfig::test(&path);
    config.admin_token = Some("secret".into());
    let state = AppState::new(config).await.unwrap();
    let app = router(state);
    let (status, _) = send(&app, get("/api/admin/posts")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let request = Request::builder()
        .uri("/api/admin/posts")
        .header("authorization", "Bearer secret")
        .body(Body::empty())
        .unwrap();
    let (status, body) = send(&app, request).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["posts"].as_array().unwrap().is_empty());
}

#[tokio::test]
async fn upload_rejects_non_images_and_accepts_png() {
    let (app, _) = setup().await;
    let boundary = "folio-boundary";
    let mut png_bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(2, 2, image::Rgb([20, 40, 60])))
        .write_to(&mut png_bytes, image::ImageFormat::Png)
        .unwrap();
    let png = png_bytes.into_inner();
    let mut body = Vec::new();
    body.extend(
        format!(
            "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"dot.png\"\r\nContent-Type: image/png\r\n\r\n"
        )
        .into_bytes(),
    );
    body.extend_from_slice(&png);
    body.extend(format!("\r\n--{boundary}--\r\n").into_bytes());
    let request = Request::builder()
        .method("POST")
        .uri("/api/admin/uploads")
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(body))
        .unwrap();
    let (status, uploaded) = send(&app, request).await;
    assert_eq!(status, StatusCode::OK, "{uploaded}");
    assert!(uploaded["url"].as_str().unwrap().ends_with(".png"));

    let junk = Request::builder()
        .method("POST")
        .uri("/api/admin/uploads")
        .header(
            "content-type",
            format!("multipart/form-data; boundary={boundary}"),
        )
        .body(Body::from(
            format!(
                "--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"a.txt\"\r\n\r\nhello\r\n--{boundary}--\r\n"
            )
            .into_bytes(),
        ))
        .unwrap();
    let (status, _) = send(&app, junk).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let _ = Duration::from_millis(1);
}

#[tokio::test]
async fn publish_rewrites_a_guessed_canonical_url() {
    let (app, _) = setup().await;
    let (status, created) = send(
        &app,
        post_json(
            "/api/admin/posts",
            json!({
                "title": "Browser check essay",
                "body_markdown": "A note.\n\n- Cover first"
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let id = created["id"].as_str().unwrap();
    let slug = created["slug"].as_str().unwrap();
    let (status, second) = send(
        &app,
        post_json(
            "/api/admin/posts",
            json!({
                "title": "Browser check essay",
                "body_markdown": "The second note with the same title."
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    let second_id = second["id"].as_str().unwrap();
    let second_slug = second["slug"].as_str().unwrap();
    assert_ne!(slug, second_slug);

    let guessed = format!("Hook.\n\nhttp://localhost:3000/posts/{slug}");
    let (status, published) = send(
        &app,
        post_json(
            &format!("/api/admin/posts/{second_id}/publish"),
            json!({
                "when": "now",
                "social_copy": guessed,
                "publish_to_facebook": true
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{published}");
    let caption = published["social"]["payload"]["fields"]["caption"]
        .as_str()
        .unwrap();
    let real = format!("http://localhost:3000/posts/{second_slug}");
    assert!(caption.contains(&real), "{caption}");
    assert!(
        !caption.contains(&format!("/posts/{slug}\n"))
            && !caption.ends_with(&format!("/posts/{slug}"))
    );
    assert_eq!(published["social_copy"], caption);
    let _ = id;
}
