use std::path::{Path, PathBuf};

use uuid::Uuid;

use crate::error::AppError;

pub async fn save_bytes(dir: &Path, bytes: &[u8], ext: &str) -> Result<String, AppError> {
    let ext = ext.trim_matches('.').to_ascii_lowercase();
    if ext != "png" && ext != "jpg" && ext != "jpeg" {
        return Err(AppError::bad("only png and jpeg images are stored"));
    }
    let ext = if ext == "jpeg" { "jpg" } else { ext.as_str() };
    tokio::fs::create_dir_all(dir).await?;
    let name = format!("{}.{}", Uuid::new_v4(), ext);
    tokio::fs::write(dir.join(&name), bytes).await?;
    Ok(format!("/media/{name}"))
}

pub fn resolve_media_file(dir: &Path, url_or_name: &str) -> Result<PathBuf, AppError> {
    let name = url_or_name.rsplit(['/', '\\']).next().unwrap_or("").trim();
    if name.is_empty()
        || name.contains("..")
        || name.contains('/')
        || name.contains('\\')
        || !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '.' || ch == '-' || ch == '_')
    {
        return Err(AppError::bad("invalid media filename"));
    }
    Ok(dir.join(name))
}

pub fn decode_upload(bytes: &[u8]) -> Result<(&'static str, image::DynamicImage), AppError> {
    if bytes.len() > 8 * 1024 * 1024 {
        return Err(AppError::bad("image must be 8 MB or smaller"));
    }
    let format = image::guess_format(bytes)
        .map_err(|_| AppError::bad("upload must be a PNG or JPEG image"))?;
    let ext = match format {
        image::ImageFormat::Png => "png",
        image::ImageFormat::Jpeg => "jpg",
        _ => return Err(AppError::bad("upload must be a PNG or JPEG image")),
    };
    let image =
        image::load_from_memory(bytes).map_err(|_| AppError::bad("could not decode that image"))?;
    let pixels = image.width() as u64 * image.height() as u64;
    if pixels > 40_000_000 {
        return Err(AppError::bad("image dimensions are too large"));
    }
    Ok((ext, image))
}
