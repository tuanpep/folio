use std::path::{Path, PathBuf};
use std::time::Duration;

use crate::error::AppError;

#[derive(Clone)]
pub struct AppConfig {
    pub database_url: String,
    pub media_dir: PathBuf,
    pub bind_addr: String,
    pub public_base_url: String,
    pub site_name: String,
    pub site_url: String,
    pub admin_token: Option<String>,
    pub facebook_page_id: Option<String>,
    pub facebook_page_access_token: Option<String>,
    pub facebook_graph_version: String,
    pub facebook_graph_api_base: String,
    pub openai_api_key: Option<String>,
    pub openai_base_url: String,
    pub openai_model: String,
    pub openai_image_model: String,
    pub worker_interval: Duration,
    pub worker_max_attempts: u32,
    pub worker_backoff_base: Duration,
    pub worker_backoff_cap: Duration,
    pub http_timeout: Duration,
    pub seed_demo: bool,
}

impl std::fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppConfig")
            .field("database_url", &self.database_url)
            .field("media_dir", &self.media_dir)
            .field("bind_addr", &self.bind_addr)
            .field("site_url", &self.site_url)
            .field("facebook_configured", &self.facebook_configured())
            .field("ai_configured", &self.ai_configured())
            .finish_non_exhaustive()
    }
}

impl AppConfig {
    pub fn from_env() -> Result<Self, AppError> {
        let manifest = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
        let database_url = env_string("DATABASE_URL")
            .unwrap_or_else(|| format!("sqlite://{}", manifest.join("data/blog.db").display()));
        let media_dir = env_string("MEDIA_DIR")
            .map(PathBuf::from)
            .unwrap_or_else(|| manifest.join("data/media"));
        let media_dir = if media_dir.is_absolute() {
            media_dir
        } else {
            std::env::current_dir().unwrap_or(manifest).join(media_dir)
        };

        Ok(Self {
            database_url,
            media_dir,
            bind_addr: env_string("BIND_ADDR").unwrap_or_else(|| "127.0.0.1:8080".into()),
            public_base_url: env_string("PUBLIC_BASE_URL")
                .unwrap_or_else(|| "http://127.0.0.1:8080".into()),
            site_name: env_string("SITE_NAME").unwrap_or_else(|| "Folio".into()),
            site_url: env_string("SITE_URL").unwrap_or_else(|| "http://localhost:3000".into()),
            admin_token: env_string("ADMIN_TOKEN"),
            facebook_page_id: env_string("FACEBOOK_PAGE_ID"),
            facebook_page_access_token: env_string("FACEBOOK_PAGE_ACCESS_TOKEN"),
            facebook_graph_version: env_string("FACEBOOK_GRAPH_VERSION")
                .unwrap_or_else(|| "v21.0".into()),
            facebook_graph_api_base: env_string("FACEBOOK_GRAPH_API_BASE")
                .unwrap_or_else(|| "https://graph.facebook.com".into()),
            openai_api_key: env_string("OPENAI_API_KEY"),
            openai_base_url: env_string("OPENAI_BASE_URL")
                .unwrap_or_else(|| "https://api.openai.com/v1".into()),
            openai_model: env_string("OPENAI_MODEL").unwrap_or_else(|| "gpt-4o-mini".into()),
            openai_image_model: env_string("OPENAI_IMAGE_MODEL")
                .unwrap_or_else(|| "dall-e-3".into()),
            worker_interval: Duration::from_secs(env_u64("WORKER_INTERVAL_SECS", 2).max(1)),
            worker_max_attempts: env_u64("WORKER_MAX_ATTEMPTS", 5).clamp(1, 20) as u32,
            worker_backoff_base: Duration::from_secs(
                env_u64("WORKER_BACKOFF_BASE_SECS", 15).max(1),
            ),
            worker_backoff_cap: Duration::from_secs(env_u64("WORKER_BACKOFF_CAP_SECS", 900).max(1)),
            http_timeout: Duration::from_secs(env_u64("HTTP_TIMEOUT_SECS", 30).max(1)),
            seed_demo: env_bool("SEED_DEMO", true),
        })
    }

    pub fn test(dir: &Path) -> Self {
        let media = dir.join("media");
        std::fs::create_dir_all(&media).expect("test media dir");
        Self {
            database_url: format!("sqlite://{}", dir.join("folio.db").display()),
            media_dir: media,
            bind_addr: "127.0.0.1:0".into(),
            public_base_url: "http://127.0.0.1:8080".into(),
            site_name: "Folio".into(),
            site_url: "http://localhost:3000".into(),
            admin_token: None,
            facebook_page_id: None,
            facebook_page_access_token: None,
            facebook_graph_version: "v21.0".into(),
            facebook_graph_api_base: "https://graph.facebook.com".into(),
            openai_api_key: None,
            openai_base_url: "https://api.openai.com/v1".into(),
            openai_model: "gpt-4o-mini".into(),
            openai_image_model: "dall-e-3".into(),
            worker_interval: Duration::from_secs(2),
            worker_max_attempts: 5,
            worker_backoff_base: Duration::from_secs(15),
            worker_backoff_cap: Duration::from_secs(900),
            http_timeout: Duration::from_secs(5),
            seed_demo: false,
        }
    }

    pub fn facebook_configured(&self) -> bool {
        present(&self.facebook_page_id) && present(&self.facebook_page_access_token)
    }

    pub fn ai_configured(&self) -> bool {
        present(&self.openai_api_key)
    }

    pub fn facebook_mode(&self) -> &'static str {
        if self.facebook_configured() {
            "live"
        } else {
            "dry_run"
        }
    }

    pub fn canonical_post_url(&self, slug: &str) -> String {
        format!(
            "{}/posts/{}",
            self.site_url.trim_end_matches('/'),
            slug.trim_matches('/')
        )
    }
}

fn present(value: &Option<String>) -> bool {
    value
        .as_deref()
        .map(str::trim)
        .is_some_and(|value| !value.is_empty())
}

fn env_string(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn env_u64(key: &str, default: u64) -> u64 {
    env_string(key)
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn env_bool(key: &str, default: bool) -> bool {
    match env_string(key).as_deref() {
        Some("1" | "true" | "TRUE" | "yes" | "on") => true,
        Some("0" | "false" | "FALSE" | "no" | "off") => false,
        _ => default,
    }
}
