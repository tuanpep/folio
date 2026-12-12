use crate::config::AppConfig;
use crate::db;
use crate::routes::router;
use crate::state::AppState;
use axum::body::Body;
use axum::http::{Request, StatusCode};
use http_body_util::BodyExt;
use serde_json::{json, Value};
use tower::ServiceExt;

const TOKEN: &str = "test-token";

async fn setup_with(
    bot_token: Option<&str>,
    admin_token: Option<&str>,
) -> (axum::Router, AppState) {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().to_path_buf();
    // Keep the temp dir alive for the app by leaking it. Tests are short-lived.
    std::mem::forget(dir);
    let mut config = AppConfig::test(&path);
    config.bot_api_token = bot_token.map(str::to_string);
    config.admin_token = admin_token.map(str::to_string);
    let state = AppState::new(config).await.unwrap();
    let app = router(state.clone());
    (app, state)
}

async fn setup() -> (axum::Router, AppState) {
    setup_with(None, None).await
}

async fn setup_bot() -> (axum::Router, AppState) {
    setup_with(Some(TOKEN), None).await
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

fn with_bearer(mut request: Request<Body>, token: &str) -> Request<Body> {
    request
        .headers_mut()
        .insert("authorization", format!("Bearer {token}").parse().unwrap());
    request
}

fn png_size(bytes: &[u8]) -> (u32, u32) {
    assert_eq!(&bytes[..8], &[137, 80, 78, 71, 13, 10, 26, 10]);
    let width = u32::from_be_bytes(bytes[16..20].try_into().unwrap());
    let height = u32::from_be_bytes(bytes[20..24].try_into().unwrap());
    (width, height)
}

async fn assert_png_cover(app: &axum::Router, url: &str) {
    let media = app.clone().oneshot(get(url)).await.unwrap();
    assert_eq!(media.status(), StatusCode::OK);
    let bytes = media.into_body().collect().await.unwrap().to_bytes();
    assert_eq!(png_size(&bytes), (1200, 630));
}

#[tokio::test]
async fn health_and_removed_social_routes() {
    let (app, _) = setup().await;
    let (status, health) = send(&app, get("/api/health")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(health["ok"], true);
    assert_eq!(health["site_name"], "Folio");
    assert!(health.get("facebook_mode").is_none());
    assert!(health.get("ai_configured").is_none());

    let (status, _) = send(&app, get("/health")).await;
    assert_eq!(status, StatusCode::OK);

    let (status, _) = send(&app, get("/api/admin/social")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = send(
        &app,
        post_json("/api/admin/enhance", json!({"title": "Nope"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
    let (status, _) = send(
        &app,
        post_json("/api/admin/images/generate", json!({"title": "Nope"})),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn admin_post_crud_publish_cover_and_tags() {
    let (app, _) = setup().await;
    let (status, created) = send(
        &app,
        post_json(
            "/api/admin/posts",
            json!({
                "title": "Shipping a Rust API",
                "subtitle": "SQLite on disk",
                "body_markdown": "Opening sentence about shipping APIs. Another sentence follows.\n\n- Migrations run on startup\n",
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
    assert!(created.get("social").is_none());
    assert!(created.get("social_copy").is_none());
    assert!(created["reading_time_minutes"].as_i64().unwrap() >= 1);
    assert_png_cover(&app, &cover).await;

    let (status, public_list) = send(&app, get("/api/posts")).await;
    assert_eq!(status, StatusCode::OK);
    assert!(public_list["posts"].as_array().unwrap().is_empty());

    let (status, published) = send(
        &app,
        post_json(&format!("/api/admin/posts/{id}/publish"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(published["status"], "published");
    assert!(published["published_at"].as_str().is_some());
    assert!(published.get("social").is_none());

    let (status, listed) = send(&app, get("/api/posts")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(listed["posts"].as_array().unwrap().len(), 1);
    let (status, detail) = send(&app, get(&format!("/api/posts/{slug}"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(detail["title"], "Shipping a Rust API");

    let (status, tags) = send(&app, get("/api/tags")).await;
    assert_eq!(status, StatusCode::OK);
    let names: Vec<&str> = tags["tags"]
        .as_array()
        .unwrap()
        .iter()
        .map(|tag| tag["name"].as_str().unwrap())
        .collect();
    assert!(names.contains(&"Rust"));
    assert!(names.contains(&"SQLite"));
    assert!(tags["tags"]
        .as_array()
        .unwrap()
        .iter()
        .any(|tag| tag["name"] == "Rust" && tag["count"] == 1));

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

    let (status, second) = send(
        &app,
        post_json(
            "/api/admin/posts",
            json!({
                "title": "Shipping a Rust API, revised",
                "body_markdown": "The second note with the same title."
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED);
    assert_ne!(second["slug"].as_str().unwrap(), slug);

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

    let (status, draft) = send(
        &app,
        post_json(&format!("/api/admin/posts/{id}/unpublish"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(draft["status"], "draft");
    let (status, _) = send(&app, get(&format!("/api/posts/{slug}"))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, _) = send(&app, delete(&format!("/api/admin/posts/{id}"))).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(&app, get(&format!("/api/admin/posts/{id}"))).await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn admin_token_gates_routes() {
    let (app, _) = setup_with(None, Some("secret")).await;
    let (status, _) = send(&app, get("/api/admin/posts")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let request = with_bearer(get("/api/admin/posts"), "secret");
    let (status, body) = send(&app, request).await;
    assert_eq!(status, StatusCode::OK);
    assert!(body["posts"].as_array().unwrap().is_empty());

    let (status, _) = send(&app, get("/api/posts")).await;
    assert_eq!(status, StatusCode::OK);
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
    assert!(uploaded["public_url"]
        .as_str()
        .unwrap()
        .ends_with(uploaded["url"].as_str().unwrap()));
    assert_eq!(uploaded["width"], 2);
    assert_eq!(uploaded["height"], 2);
    assert_eq!(uploaded["content_type"], "image/png");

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
}

#[tokio::test]
async fn bot_api_without_a_token_is_unavailable() {
    let (app, _) = setup_with(Some("   "), None).await;
    for request in [
        get("/api/bot/posts"),
        post_json("/api/bot/posts", json!({"title": "Hello"})),
        with_bearer(get("/api/bot/posts"), "anything"),
    ] {
        let (status, body) = send(&app, request).await;
        assert_eq!(status, StatusCode::SERVICE_UNAVAILABLE, "{body}");
        assert_eq!(body["error"], "service unavailable");
    }

    let (status, _) = send(&app, get("/api/posts")).await;
    assert_eq!(status, StatusCode::OK);
    let (status, _) = send(&app, get("/api/health")).await;
    assert_eq!(status, StatusCode::OK);
}

#[tokio::test]
async fn bot_api_rejects_missing_and_invalid_tokens() {
    let (app, _) = setup_bot().await;
    let (status, missing) = send(&app, get("/api/bot/posts")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{missing}");

    let (status, _) = send(&app, with_bearer(get("/api/bot/posts"), "wrong")).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let basic = Request::builder()
        .uri("/api/bot/posts")
        .header("authorization", "Basic dGVzdA==")
        .body(Body::empty())
        .unwrap();
    let (status, _) = send(&app, basic).await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, empty_scheme) = send(
        &app,
        Request::builder()
            .uri("/api/bot/posts")
            .header("authorization", "Bearer")
            .body(Body::empty())
            .unwrap(),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED, "{empty_scheme}");

    let (status, listed) = send(&app, with_bearer(get("/api/bot/posts"), TOKEN)).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    assert_eq!(listed["posts"].as_array().unwrap().len(), 0);
    assert_eq!(listed["total"], 0);

    let (status, created) = send(
        &app,
        with_bearer(
            post_json(
                "/api/bot/posts",
                json!({"title": "Authed", "body_markdown": "Hi"}),
            ),
            TOKEN,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    assert_eq!(created["title"], "Authed");
    assert!(created["cover_image_url"].is_null());
}

#[tokio::test]
async fn bot_post_crud_filters_and_auto_cover() {
    let (app, _) = setup_bot().await;

    let (status, created) = send(
        &app,
        with_bearer(
            post_json(
                "/api/bot/posts",
                json!({
                    "title": "Bot notes",
                    "slug": "bot-notes",
                    "subtitle": "From the API",
                    "excerpt": "A short excerpt for the card.",
                    "body_markdown": "The body of the note.\n\n```rust\nfn main() {}\n```\n",
                    "tags": ["Bots", "Rust"],
                    "status": "draft",
                    "auto_cover": true,
                    "theme": "forest"
                }),
            ),
            TOKEN,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let id = created["id"].as_str().unwrap().to_string();
    let cover = created["cover_image_url"].as_str().unwrap().to_string();
    assert_eq!(created["slug"], "bot-notes");
    assert_eq!(created["status"], "draft");
    assert_eq!(created["theme"], "forest");
    assert_eq!(created["excerpt"], "A short excerpt for the card.");
    assert_eq!(created["tags"][0], "Bots");
    assert_png_cover(&app, &cover).await;

    let (status, by_slug) = send(&app, with_bearer(get("/api/bot/posts/bot-notes"), TOKEN)).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(by_slug["id"], id);

    let (status, other) = send(
        &app,
        with_bearer(
            post_json(
                "/api/bot/posts",
                json!({
                    "title": "Published elsewhere",
                    "body_markdown": "Visible.",
                    "tags": ["Notes"],
                    "status": "published"
                }),
            ),
            TOKEN,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{other}");
    let other_slug = other["slug"].as_str().unwrap().to_string();
    assert!(other["cover_image_url"].is_null());
    let (status, public_post) = send(&app, get(&format!("/api/posts/{other_slug}"))).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(public_post["title"], "Published elsewhere");

    let (status, drafts) = send(
        &app,
        with_bearer(get("/api/bot/posts?status=draft&tag=rust"), TOKEN),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{drafts}");
    assert_eq!(drafts["total"], 1);
    assert_eq!(drafts["posts"][0]["id"], id);

    let (status, page) = send(
        &app,
        with_bearer(get("/api/bot/posts?limit=1&offset=1"), TOKEN),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(page["posts"].as_array().unwrap().len(), 1);
    assert_eq!(page["total"], 2);
    assert_eq!(page["limit"], 1);
    assert_eq!(page["offset"], 1);

    let (status, _bad_limit) = send(&app, with_bearer(get("/api/bot/posts?limit=0"), TOKEN)).await;
    assert_eq!(status, StatusCode::BAD_REQUEST);
    let (status, bad_status) = send(
        &app,
        with_bearer(
            post_json(
                "/api/bot/posts",
                json!({"title": "Nope", "status": "scheduled"}),
            ),
            TOKEN,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{bad_status}");

    let (status, patched) = send(
        &app,
        with_bearer(
            patch_json(
                &format!("/api/bot/posts/{id}"),
                json!({
                    "title": "Bot notes, revised",
                    "status": "published",
                    "auto_cover": true
                }),
            ),
            TOKEN,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{patched}");
    assert_eq!(patched["title"], "Bot notes, revised");
    assert_eq!(patched["status"], "published");
    assert_eq!(patched["slug"], "bot-notes");
    let new_cover = patched["cover_image_url"].as_str().unwrap();
    assert_ne!(new_cover, cover);
    assert_png_cover(&app, new_cover).await;

    let (status, public_detail) = send(&app, get("/api/posts/bot-notes")).await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(public_detail["title"], "Bot notes, revised");

    let (status, unpublished) = send(
        &app,
        with_bearer(
            patch_json("/api/bot/posts/bot-notes", json!({"status": "draft"})),
            TOKEN,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK);
    assert_eq!(unpublished["status"], "draft");
    let (status, _) = send(&app, get("/api/posts/bot-notes")).await;
    assert_eq!(status, StatusCode::NOT_FOUND);

    let (status, duplicate) = send(
        &app,
        with_bearer(
            post_json(
                "/api/bot/posts",
                json!({"title": "Copy", "slug": "bot-notes"}),
            ),
            TOKEN,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::BAD_REQUEST, "{duplicate}");

    let (status, removed) = send(
        &app,
        with_bearer(delete(&format!("/api/bot/posts/{id}")), TOKEN),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{removed}");
    assert_eq!(removed["deleted"], id);
    let (status, _) = send(
        &app,
        with_bearer(get(&format!("/api/bot/posts/{id}")), TOKEN),
    )
    .await;
    assert_eq!(status, StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn bot_media_and_cover_endpoints() {
    let (app, _) = setup_bot().await;
    let (status, _) = send(
        &app,
        post_json(
            "/api/bot/covers",
            json!({"title": "Open", "subtitle": "Graph", "tags": ["Notes"]}),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::UNAUTHORIZED);

    let (status, cover) = send(
        &app,
        with_bearer(
            post_json(
                "/api/bot/covers",
                json!({
                    "title": "Open graph",
                    "subtitle": "A generated card",
                    "tags": ["Notes"],
                    "theme": "dusk"
                }),
            ),
            TOKEN,
        ),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{cover}");
    assert_eq!(cover["width"], 1200);
    assert_eq!(cover["height"], 630);
    assert_eq!(cover["content_type"], "image/png");
    let url = cover["url"].as_str().unwrap();
    assert!(cover["public_url"].as_str().unwrap().ends_with(url));
    assert_png_cover(&app, url).await;

    let boundary = "folio-bot";
    let mut png_bytes = std::io::Cursor::new(Vec::new());
    image::DynamicImage::ImageRgb8(image::RgbImage::from_pixel(3, 4, image::Rgb([9, 8, 7])))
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
    let request = with_bearer(
        Request::builder()
            .method("POST")
            .uri("/api/bot/media")
            .header(
                "content-type",
                format!("multipart/form-data; boundary={boundary}"),
            )
            .body(Body::from(body))
            .unwrap(),
        TOKEN,
    );
    let (status, uploaded) = send(&app, request).await;
    assert_eq!(status, StatusCode::OK, "{uploaded}");
    assert_eq!(uploaded["width"], 3);
    assert_eq!(uploaded["height"], 4);
    assert!(uploaded["bytes"].as_u64().unwrap() > 0);
    assert!(uploaded["public_url"]
        .as_str()
        .unwrap()
        .ends_with(uploaded["url"].as_str().unwrap()));
}

#[tokio::test]
async fn legacy_social_tables_do_not_block_posts() {
    let (app, state) = setup().await;
    db::migrate(&state.db).await.unwrap();

    let (status, created) = send(
        &app,
        post_json(
            "/api/admin/posts",
            json!({
                "title": "Already in production",
                "body_markdown": "This row predates the bot API."
            }),
        ),
    )
    .await;
    assert_eq!(status, StatusCode::CREATED, "{created}");
    let id = created["id"].as_str().unwrap();
    let now = "2020-01-01T00:00:00Z";
    sqlx::query(
        "INSERT INTO social_posts (id, post_id, platform, copy, image_url, canonical_url, status, external_post_id, scheduled_at, published_at, last_error, attempt_count, next_attempt_at, payload_json, created_at, updated_at) \
         VALUES ('legacy-social', ?, 'facebook', 'old caption', NULL, NULL, 'dry_run', 'fb-1', NULL, NULL, NULL, 1, NULL, '{\"dry_run\":true}', ?, ?)",
    )
    .bind(id)
    .bind(now)
    .bind(now)
    .execute(&state.db)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO delivery_attempts (id, social_post_id, attempted_at, mode, success, request_payload, response_body, error, external_post_id) \
         VALUES ('legacy-attempt', 'legacy-social', ?, 'dry_run', 1, NULL, NULL, NULL, 'fb-1')",
    )
    .bind(now)
    .execute(&state.db)
    .await
    .unwrap();

    let (status, listed) = send(&app, get("/api/admin/posts")).await;
    assert_eq!(status, StatusCode::OK, "{listed}");
    assert_eq!(listed["posts"].as_array().unwrap().len(), 1);
    assert_eq!(listed["posts"][0]["title"], "Already in production");

    let (status, published) = send(
        &app,
        post_json(&format!("/api/admin/posts/{id}/publish"), json!({})),
    )
    .await;
    assert_eq!(status, StatusCode::OK, "{published}");
    assert_eq!(published["status"], "published");

    let (status, _) = send(&app, delete(&format!("/api/admin/posts/{id}"))).await;
    assert_eq!(status, StatusCode::OK);
    let remaining: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM social_posts")
        .fetch_one(&state.db)
        .await
        .unwrap();
    assert_eq!(remaining, 0);
}
