use reqwest::Client;

use crate::config::AppConfig;
use crate::db;
use crate::error::AppError;
use crate::publisher::PublisherSet;

#[derive(Clone)]
pub struct AppState {
    pub db: sqlx::SqlitePool,
    pub config: AppConfig,
    pub http: Client,
    pub publishers: PublisherSet,
}

impl AppState {
    pub async fn new(config: AppConfig) -> Result<Self, AppError> {
        std::fs::create_dir_all(&config.media_dir)?;
        let db = db::connect(&config.database_url).await?;
        db::migrate(&db).await?;
        let http = Client::builder()
            .timeout(config.http_timeout)
            .connect_timeout(std::time::Duration::from_secs(5))
            .build()
            .map_err(|err| AppError::internal(err.to_string()))?;
        let publishers = PublisherSet::from_config(&config, http.clone());
        Ok(Self {
            db,
            config,
            http,
            publishers,
        })
    }
}
