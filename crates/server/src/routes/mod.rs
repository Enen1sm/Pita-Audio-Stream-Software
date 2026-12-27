use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, State};
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::routing::{get, post};
use pita_shared::model::{
    CatalogOverviewResponse, HealthResponse, RecordPlayRequest, TrackDetailResponse,
};
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::AppState;
use crate::error::AppError;
use crate::modules::{library, player};

/// Builds the Axum router with API endpoints, Range streaming, CORS, tracing, and SPA static serving.
pub fn build_router(state: AppState) -> Router {
    let api_router = Router::new()
        .route("/health", get(health_handler))
        .route("/catalog/overview", get(catalog_overview_handler))
        .route("/tracks/{id}", get(track_detail_handler))
        .route("/tracks/{id}/stream", get(track_stream_handler))
        .route("/tracks/{id}/play", post(record_play_handler));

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

async fn track_detail_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<TrackDetailResponse>, AppError> {
    let detail = player::fetch_track_detail(&state.pool, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(detail))
}

async fn track_stream_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    req: Request<Body>,
) -> Result<Response, AppError> {
    player::stream_track_with_range(&state.pool, &state.config, &id, req).await
}

async fn record_play_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<RecordPlayRequest>,
) -> Result<StatusCode, AppError> {
    player::record_play_event(&state.pool, &id, payload.played_ms).await?;
    Ok(StatusCode::NO_CONTENT)
}
