use axum::Json;
use axum::Router;
use axum::extract::State;
use axum::routing::get;
use pita_shared::model::{CatalogOverviewResponse, HealthResponse};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::AppState;
use crate::error::AppError;
use crate::modules::library;

/// Builds the Axum router with API endpoints, CORS, tracing, and optional SPA static serving.
pub fn build_router(state: AppState) -> Router {
    let api_router = Router::new()
        .route("/health", get(health_handler))
        .route("/catalog/overview", get(catalog_overview_handler));

    let cors = if let Ok(origin) = state.config.cors_origin.parse::<axum::http::HeaderValue>() {
        CorsLayer::new()
            .allow_origin(origin)
            .allow_methods(Any)
            .allow_headers(Any)
    } else {
        CorsLayer::permissive()
    };

    let mut router = Router::new()
        .nest("/api", api_router)
        .layer(cors)
        .layer(TraceLayer::new_for_http())
        .with_state(state.clone());

    let index_path = state.config.static_dir.join("index.html");
    if state.config.static_dir.exists() && index_path.exists() {
        let spa_service =
            ServeDir::new(&state.config.static_dir).not_found_service(ServeFile::new(index_path));
        router = router.fallback_service(spa_service);
    }

    router
}

async fn health_handler(State(state): State<AppState>) -> Result<Json<HealthResponse>, AppError> {
    let track_count = library::count_tracks(&state.pool).await?;
    Ok(Json(HealthResponse {
        status: "ok".to_string(),
        app_name: "Pita".to_string(),
        version: env!("CARGO_PKG_VERSION").to_string(),
        track_count,
    }))
}

async fn catalog_overview_handler(
    State(state): State<AppState>,
) -> Result<Json<CatalogOverviewResponse>, AppError> {
    let overview = library::fetch_catalog_overview(&state.pool).await?;
    Ok(Json(overview))
}
