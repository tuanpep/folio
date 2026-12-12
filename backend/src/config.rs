use std::path::{Path, PathBuf};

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
    pub bot_api_token: Option<String>,
    pub seed_demo: bool,
}

impl std::fmt::Debug for AppConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("AppConfig")
            .field("database_url", &self.database_url)
            .field("media_dir", &self.media_dir)
            .field("bind_addr", &self.bind_addr)
            .field("site_url", &self.site_url)
            .field("admin_configured", &self.admin_token().is_some())
            .field("bot_configured", &self.bot_configured())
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
            bot_api_token: env_string("BOT_API_TOKEN"),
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
            bot_api_token: None,
            seed_demo: false,
        }
    }

    pub fn admin_token(&self) -> Option<&str> {
        present(self.admin_token.as_deref())
    }

    pub fn bot_token(&self) -> Option<&str> {
        present(self.bot_api_token.as_deref())
    }

    pub fn bot_configured(&self) -> bool {
        self.bot_token().is_some()
    }

    pub fn public_url(&self, path: &str) -> String {
        if path.starts_with("http://") || path.starts_with("https://") {
            return path.to_string();
        }
        let base = self.public_base_url.trim_end_matches('/');
        if path.starts_with('/') {
            format!("{base}{path}")
        } else {
            format!("{base}/{path}")
        }
    }
}

fn present(value: Option<&str>) -> Option<&str> {
    value.map(str::trim).filter(|value| !value.is_empty())
}

fn env_string(key: &str) -> Option<String> {
    std::env::var(key)
        .ok()
        .map(|value| value.trim().to_string())
        .filter(|value| !value.is_empty())
}

fn env_bool(key: &str, default: bool) -> bool {
    match env_string(key).as_deref() {
        Some("1" | "true" | "TRUE" | "yes" | "on") => true,
        Some("0" | "false" | "FALSE" | "no" | "off") => false,
        _ => default,
    }
}
