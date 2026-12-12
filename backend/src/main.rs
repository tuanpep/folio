use std::path::Path;

use folio::config::AppConfig;
use folio::routes::router;
use folio::seed;
use folio::state::AppState;
use tower_http::trace::TraceLayer;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    dotenvy::dotenv().ok();
    let manifest_env = Path::new(env!("CARGO_MANIFEST_DIR")).join(".env");
    dotenvy::from_path(manifest_env).ok();

    let filter = EnvFilter::try_from_default_env()
        .unwrap_or_else(|_| EnvFilter::new("folio=info,tower_http=info"));
    tracing_subscriber::fmt().with_env_filter(filter).init();

    let config = AppConfig::from_env()?;
    let bot = config.bot_configured();
    let addr = config.bind_addr.clone();
    let state = AppState::new(config).await?;
    if state.config.seed_demo {
        seed::seed_if_empty(&state).await?;
    }

    tracing::info!(%addr, bot, "folio listening");
    if !bot {
        tracing::warn!("BOT_API_TOKEN is unset; /api/bot/* returns 503 until it is configured");
    }

    let app = router(state).layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    axum::serve(listener, app).await?;
    Ok(())
}
