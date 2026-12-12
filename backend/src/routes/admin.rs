use axum::extract::{FromRequestParts, Multipart, Path, State};
use axum::http::request::Parts;
use axum::routing::{get, post};
use axum::{Json, Router};
use serde_json::json;

use crate::clock::{normalize_iso, parse_iso};
use crate::cover::{self, CoverOptions, CoverTheme};
use crate::db::{self, NewPost, PostPatch, QueuedSocial};
use crate::enhance::{self, EnhanceInput};
use crate::error::AppError;
use crate::llm::{self, OpenAiClient};
use crate::media;
use crate::models::{
    AdminPost, AiImageBody, CoverBody, CreatePost, EnhanceBody, PublishBody, UpdatePost,
};
use crate::state::AppState;
use crate::worker;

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
        .route("/images/generate", post(generate_image))
        .route("/enhance", post(enhance))
        .route("/social", get(list_social))
        .route("/social/{id}/retry", post(retry_social))
}

struct AdminAuth;

impl FromRequestParts<AppState> for AdminAuth {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(expected) = state.config.admin_token.as_deref() else {
            return Ok(Self);
        };
        let provided = parts
            .headers
            .get(axum::http::header::AUTHORIZATION)
            .and_then(|value| value.to_str().ok());
        match provided {
            Some(value) if value == format!("Bearer {expected}") => Ok(Self),
            _ => Err(AppError::Unauthorized),
        }
    }
}

async fn list_posts(
    State(state): State<AppState>,
    _: AdminAuth,
) -> Result<Json<serde_json::Value>, AppError> {
    let posts = db::list_posts(&state.db, false).await?;
    let socials = db::social_map(&state.db).await?;
    let posts = posts
        .into_iter()
        .map(|post| AdminPost {
            social: socials.get(&post.id).cloned(),
            post,
        })
        .collect::<Vec<_>>();
    Ok(Json(json!({ "posts": posts })))
}

async fn get_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
) -> Result<Json<AdminPost>, AppError> {
    let post = db::get_post(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    let social = db::social_for_post(&state.db, &id).await?;
    Ok(Json(AdminPost { post, social }))
}

async fn create_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Json(body): Json<CreatePost>,
) -> Result<(axum::http::StatusCode, Json<AdminPost>), AppError> {
    let theme = theme_or_default(body.theme.as_deref())?;
    let tags = body.tags.clone().unwrap_or_default();
    let mut cover = blank(body.cover_image_url.clone());
    if cover.is_none() {
        cover = Some(
            render_and_store(
                &state,
                &body.title,
                body.subtitle.as_deref(),
                tags.first(),
                theme,
            )
            .await?,
        );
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
            theme: theme.as_str().into(),
        },
    )
    .await?;
    Ok((
        axum::http::StatusCode::CREATED,
        Json(AdminPost { post, social: None }),
    ))
}

async fn update_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
    Json(body): Json<UpdatePost>,
) -> Result<Json<AdminPost>, AppError> {
    let theme = match body
        .theme
        .as_deref()
        .map(str::trim)
        .filter(|theme| !theme.is_empty())
    {
        Some(theme) => Some(theme_or_default(Some(theme))?.as_str().to_string()),
        None => None,
    };
    let post = db::update_post(
        &state.db,
        &id,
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
            social_copy: body.social_copy.clone(),
            clear_social_copy: body
                .social_copy
                .as_deref()
                .is_some_and(|value| value.trim().is_empty()),
        },
    )
    .await?;
    let social = db::social_for_post(&state.db, &id).await?;
    Ok(Json(AdminPost { post, social }))
}

async fn delete_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
) -> Result<Json<serde_json::Value>, AppError> {
    db::delete_post(&state.db, &id).await?;
    Ok(Json(json!({ "deleted": id })))
}

async fn unpublish_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
) -> Result<Json<AdminPost>, AppError> {
    db::mark_draft(&state.db, &id).await?;
    let post = db::get_post(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    let social = db::social_for_post(&state.db, &id).await?;
    Ok(Json(AdminPost { post, social }))
}

async fn publish_post(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
    Json(body): Json<PublishBody>,
) -> Result<Json<AdminPost>, AppError> {
    let mut post = db::get_post(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    if post.cover_image_url.is_none() {
        let theme = theme_or_default(Some(&post.theme))?;
        let url = render_and_store(
            &state,
            &post.title,
            post.subtitle.as_deref(),
            post.tags.first(),
            theme,
        )
        .await?;
        db::set_cover(&state.db, &id, &url).await?;
        post.cover_image_url = Some(url);
    }

    let canonical = state.config.canonical_post_url(&post.slug);
    let copy = match blank(body.social_copy.clone()).or_else(|| blank(post.social_copy.clone())) {
        Some(copy) => copy,
        None => {
            let enhanced = enhance::deterministic(&EnhanceInput {
                title: post.title.clone(),
                subtitle: post.subtitle.clone(),
                body_markdown: post.body_markdown.clone(),
                tags: post.tags.clone(),
                canonical_url: canonical.clone(),
            });
            enhanced.full_text
        }
    };
    let copy = enhance::align_canonical_url(&copy, &state.config.site_url, &canonical);
    db::set_social_copy(&state.db, &id, &copy).await?;

    let when = body.when.trim();
    let social = if when == "now" {
        db::mark_published(&state.db, &id).await?;
        if body.publish_to_facebook {
            let social_id = db::queue_social(
                &state.db,
                QueuedSocial {
                    post_id: id.clone(),
                    copy,
                    image_url: post.cover_image_url.clone(),
                    canonical_url: state.config.canonical_post_url(&post.slug),
                    scheduled_at: None,
                },
            )
            .await?;
            Some(worker::process_social_now(&state, &social_id).await?)
        } else {
            None
        }
    } else if when == "schedule" {
        let raw = body
            .scheduled_at
            .as_deref()
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .ok_or_else(|| AppError::bad("scheduled_at is required"))?;
        let when_at = parse_iso(raw).map_err(AppError::bad)?;
        if when_at <= chrono::Utc::now() {
            return Err(AppError::bad("scheduled_at must be in the future"));
        }
        let scheduled_at = normalize_iso(raw).map_err(AppError::bad)?;
        db::mark_scheduled(&state.db, &id, &scheduled_at).await?;
        if body.publish_to_facebook {
            let social_id = db::queue_social(
                &state.db,
                QueuedSocial {
                    post_id: id.clone(),
                    copy,
                    image_url: post.cover_image_url.clone(),
                    canonical_url: state.config.canonical_post_url(&post.slug),
                    scheduled_at: Some(scheduled_at),
                },
            )
            .await?;
            db::get_social(&state.db, &social_id).await?
        } else {
            None
        }
    } else {
        return Err(AppError::bad("when must be 'now' or 'schedule'"));
    };

    let post = db::get_post(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(AdminPost { post, social }))
}

async fn upload(
    State(state): State<AppState>,
    _: AdminAuth,
    mut multipart: Multipart,
) -> Result<Json<serde_json::Value>, AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| AppError::bad(err.to_string()))?
    {
        if field.name() != Some("file") {
            continue;
        }
        let bytes = field
            .bytes()
            .await
            .map_err(|err| AppError::bad(err.to_string()))?;
        let (ext, _) = media::decode_upload(&bytes)?;
        let url = media::save_bytes(&state.config.media_dir, &bytes, ext).await?;
        return Ok(Json(json!({
            "url": url,
            "bytes": bytes.len(),
            "content_type": if ext == "png" { "image/png" } else { "image/jpeg" },
        })));
    }
    Err(AppError::bad("missing file field"))
}

async fn generate_cover(
    State(state): State<AppState>,
    _: AdminAuth,
    Json(body): Json<CoverBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let theme = theme_or_default(body.theme.as_deref())?;
    let url = render_and_store(
        &state,
        &body.title,
        body.subtitle.as_deref(),
        body.tag.as_ref().or(None),
        theme,
    )
    .await?;
    Ok(Json(json!({
        "url": url,
        "width": cover::COVER_WIDTH,
        "height": cover::COVER_HEIGHT,
        "source": "builtin",
        "fallback_reason": null,
    })))
}

async fn generate_image(
    State(state): State<AppState>,
    _: AdminAuth,
    Json(body): Json<AiImageBody>,
) -> Result<Json<serde_json::Value>, AppError> {
    let theme = theme_or_default(body.theme.as_deref())?;
    let title = body.title.trim();
    if title.is_empty() {
        return Err(AppError::bad("title is required"));
    }
    let (background, source, fallback_reason) =
        if let Some(key) = state.config.openai_api_key.clone() {
            match llm::generate_background(
                &state.http,
                &key,
                &state.config.openai_base_url,
                &state.config.openai_image_model,
                &llm::image_prompt(title, body.prompt.as_deref()),
            )
            .await
            {
                Ok(image) => (Some(image), "openai", None),
                Err(err) => (
                    None,
                    "builtin",
                    Some(format!(
                        "AI image generation failed, so Folio used the built-in cover: {err}"
                    )),
                ),
            }
        } else {
            (
                None,
                "builtin",
                Some("OPENAI_API_KEY is not configured, so Folio used the built-in cover.".into()),
            )
        };
    let png = cover::render_cover_png(&CoverOptions {
        title: title.to_string(),
        subtitle: body.subtitle,
        tag: body.tag,
        theme,
        brand: state.config.site_name.clone(),
        background,
    })
    .map_err(AppError::internal)?;
    let url = media::save_bytes(&state.config.media_dir, &png, "png").await?;
    Ok(Json(json!({
        "url": url,
        "width": cover::COVER_WIDTH,
        "height": cover::COVER_HEIGHT,
        "source": source,
        "fallback_reason": fallback_reason,
    })))
}

async fn enhance(
    State(state): State<AppState>,
    _: AdminAuth,
    Json(body): Json<EnhanceBody>,
) -> Result<Json<enhance::EnhanceOutput>, AppError> {
    if body.title.trim().is_empty() {
        return Err(AppError::bad("title is required"));
    }
    if body.canonical_url.trim().is_empty() {
        return Err(AppError::bad("canonical_url is required"));
    }
    let client = state
        .config
        .openai_api_key
        .as_ref()
        .map(|key| OpenAiClient {
            http: state.http.clone(),
            api_key: key.clone(),
            base_url: state.config.openai_base_url.clone(),
            model: state.config.openai_model.clone(),
        });
    let llm_ref = client
        .as_ref()
        .map(|client| client as &dyn enhance::CompletionClient);
    let output = enhance::enhance(
        &EnhanceInput {
            title: body.title,
            subtitle: body.subtitle,
            body_markdown: body.body_markdown,
            tags: body.tags,
            canonical_url: body.canonical_url,
        },
        llm_ref,
    )
    .await;
    Ok(Json(output))
}

async fn list_social(
    State(state): State<AppState>,
    _: AdminAuth,
) -> Result<Json<serde_json::Value>, AppError> {
    let deliveries = db::list_social(&state.db).await?;
    Ok(Json(json!({ "deliveries": deliveries })))
}

async fn retry_social(
    State(state): State<AppState>,
    _: AdminAuth,
    Path(id): Path<String>,
) -> Result<Json<crate::models::SocialDelivery>, AppError> {
    let existing = db::get_social(&state.db, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    if existing.status == "published" {
        return Err(AppError::bad("this delivery was already published"));
    }
    db::requeue_social(&state.db, &id).await?;
    let delivery = worker::process_social_now(&state, &id).await?;
    Ok(Json(delivery))
}

fn theme_or_default(value: Option<&str>) -> Result<CoverTheme, AppError> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(CoverTheme::Ink),
        Some(value) => CoverTheme::parse(value).ok_or_else(|| {
            AppError::bad(format!(
                "unknown theme '{value}'. Use ink, ocean, ember, forest, or dusk."
            ))
        }),
    }
}

fn blank(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

async fn render_and_store(
    state: &AppState,
    title: &str,
    subtitle: Option<&str>,
    tag: Option<&String>,
    theme: CoverTheme,
) -> Result<String, AppError> {
    let png = cover::render_cover_png(&CoverOptions {
        title: title.to_string(),
        subtitle: subtitle.map(str::to_string),
        tag: tag.cloned(),
        theme,
        brand: state.config.site_name.clone(),
        background: None,
    })
    .map_err(AppError::internal)?;
    media::save_bytes(&state.config.media_dir, &png, "png").await
}
