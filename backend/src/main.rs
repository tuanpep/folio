use std::path::Path;

use folio::config::AppConfig;
use folio::routes::router;
use folio::seed;
use folio::state::AppState;
use folio::worker;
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
    let facebook_mode = config.facebook_mode();
    let ai = config.ai_configured();
    let addr = config.bind_addr.clone();
    let state = AppState::new(config).await?;
    if state.config.seed_demo {
        seed::seed_if_empty(&state).await?;
    }

    tracing::info!(%addr, facebook = facebook_mode, ai, "folio listening");
    if facebook_mode == "dry_run" {
        tracing::info!(
            "Facebook credentials are not set; publishes are validated and stored as dry_run"
        );
    }

    let app = router(state.clone()).layer(TraceLayer::new_for_http());
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tokio::spawn(worker::run(state));
    axum::serve(listener, app).await?;
    Ok(())
}
