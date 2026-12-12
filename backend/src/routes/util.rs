use axum::extract::Multipart;
use serde_json::{json, Value};

use crate::cover::{self, CoverOptions, CoverTheme};
use crate::error::AppError;
use crate::media;
use crate::state::AppState;

pub struct StoredImage {
    pub url: String,
    pub bytes: usize,
    pub content_type: &'static str,
    pub width: u32,
    pub height: u32,
}

pub fn parse_theme(value: Option<&str>) -> Result<CoverTheme, AppError> {
    match value.map(str::trim).filter(|value| !value.is_empty()) {
        None => Ok(CoverTheme::Ink),
        Some(value) => CoverTheme::parse(value).ok_or_else(|| {
            AppError::bad(format!(
                "unknown theme '{value}'. Use ink, ocean, ember, forest, or dusk."
            ))
        }),
    }
}

pub fn blank(value: Option<String>) -> Option<String> {
    value
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

pub fn image_json(state: &AppState, image: &StoredImage) -> Value {
    json!({
        "url": image.url,
        "public_url": state.config.public_url(&image.url),
        "bytes": image.bytes,
        "content_type": image.content_type,
        "width": image.width,
        "height": image.height,
    })
}

pub async fn store_generated_cover(
    state: &AppState,
    title: &str,
    subtitle: Option<&str>,
    tag: Option<&str>,
    theme: CoverTheme,
) -> Result<StoredImage, AppError> {
    let title = title.trim();
    if title.is_empty() {
        return Err(AppError::bad("title is required"));
    }
    let png = cover::render_cover_png(&CoverOptions {
        title: title.to_string(),
        subtitle: subtitle
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        tag: tag
            .map(str::trim)
            .filter(|value| !value.is_empty())
            .map(str::to_string),
        theme,
        brand: state.config.site_name.clone(),
        background: None,
    })
    .map_err(AppError::internal)?;
    let bytes = png.len();
    let url = media::save_bytes(&state.config.media_dir, &png, "png").await?;
    Ok(StoredImage {
        url,
        bytes,
        content_type: "image/png",
        width: cover::COVER_WIDTH,
        height: cover::COVER_HEIGHT,
    })
}

pub async fn read_image_upload(mut multipart: Multipart) -> Result<Vec<u8>, AppError> {
    while let Some(field) = multipart
        .next_field()
        .await
        .map_err(|err| AppError::bad(err.to_string()))?
    {
        if field.name() != Some("file") {
            continue;
        }
        return field
            .bytes()
            .await
            .map(|bytes| bytes.to_vec())
            .map_err(|err| AppError::bad(err.to_string()));
    }
    Err(AppError::bad("missing file field"))
}

pub async fn store_upload(state: &AppState, bytes: &[u8]) -> Result<StoredImage, AppError> {
    let (ext, image) = media::decode_upload(bytes)?;
    let width = image.width();
    let height = image.height();
    let url = media::save_bytes(&state.config.media_dir, bytes, ext).await?;
    let content_type = if ext == "png" {
        "image/png"
    } else {
        "image/jpeg"
    };
    Ok(StoredImage {
        url,
        bytes: bytes.len(),
        content_type,
        width,
        height,
    })
}

pub fn first_tag(tags: &[String]) -> Option<&str> {
    tags.first().map(String::as_str)
}
