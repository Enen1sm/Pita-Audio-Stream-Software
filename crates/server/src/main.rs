use std::net::SocketAddr;

use pita_server::AppState;
use pita_server::config::AppConfig;
use pita_server::db::init_pool_and_migrate;
use pita_server::modules::{library, storage};
use pita_server::routes::build_router;
use tracing_subscriber::EnvFilter;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let _ = dotenvy::dotenv();

    tracing_subscriber::fmt()
        .with_env_filter(
            EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")),
        )
        .init();

    let config = AppConfig::from_env();
    storage::ensure_audio_dir(&config.audio_dir)?;
    let pool = init_pool_and_migrate(&config.database_url).await?;

    if config.seed_demo
        && library::seeder::seed_demo_catalog_if_empty(&pool, &config.audio_dir).await?
    {
        tracing::info!(
            "Katalog demo CC0 1.0 berhasil disiapkan di {:?}",
            config.audio_dir
        );
    }

    let addr: SocketAddr = format!("{}:{}", config.host, config.port).parse()?;
    let state = AppState::new(pool, config);
    let app = build_router(state);

    tracing::info!("Pita server mendengarkan di http://{addr}");
    let listener = tokio::net::TcpListener::bind(addr).await?;
    axum::serve(listener, app).await?;

    Ok(())
}
