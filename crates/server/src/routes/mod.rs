use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{Path, Query, State};
use axum::http::{Request, StatusCode};
use axum::response::Response;
use axum::routing::{delete, get, post, put};
use pita_shared::model::{
    AddPlaylistTrackRequest, AlbumDetailResponse, ArtistDetailResponse, CatalogOverviewResponse,
    CreatePlaylistRequest, FavoriteStatusResponse, HealthResponse, LibraryOverviewResponse,
    PlaylistDetailResponse, PlaylistSummary, RecordPlayRequest, ReorderPlaylistRequest,
    SearchResponse, TrackDetailResponse, UpdatePlaylistRequest,
};
use serde::Deserialize;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::AppState;
use crate::error::AppError;
use crate::modules::{library, player};

#[derive(Debug, Deserialize)]
struct SearchQueryParams {
    #[serde(default)]
    q: String,
}

/// Builds the Axum router with API endpoints, Range streaming, CORS, tracing, and SPA static serving.
pub fn build_router(state: AppState) -> Router {
    let api_router = Router::new()
        .route("/health", get(health_handler))
        .route("/catalog/overview", get(catalog_overview_handler))
        .route("/search", get(search_handler))
        .route("/albums/{id}", get(album_detail_handler))
        .route("/artists/{id}", get(artist_detail_handler))
        .route("/library", get(library_overview_handler))
        .route("/playlists", post(create_playlist_handler))
        .route(
            "/playlists/{id}",
            get(playlist_detail_handler)
                .patch(update_playlist_handler)
                .delete(delete_playlist_handler),
        )
        .route("/playlists/{id}/tracks", post(add_playlist_track_handler))
        .route(
            "/playlists/{id}/tracks/{position}",
            delete(remove_playlist_track_handler),
        )
        .route(
            "/playlists/{id}/tracks/reorder",
            put(reorder_playlist_track_handler),
        )
        .route("/favorites/ids", get(favorite_ids_handler))
        .route(
            "/favorites/{track_id}",
            post(add_favorite_handler).delete(remove_favorite_handler),
        )
        .route("/history", delete(clear_history_handler))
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
            ServeDir::new(&state.config.static_dir).fallback(ServeFile::new(index_path));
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

async fn search_handler(
    State(state): State<AppState>,
    Query(params): Query<SearchQueryParams>,
) -> Result<Json<SearchResponse>, AppError> {
    let res = library::search_catalog(&state.pool, &params.q).await?;
    Ok(Json(res))
}

async fn album_detail_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<AlbumDetailResponse>, AppError> {
    let detail = library::fetch_album_detail(&state.pool, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(detail))
}

async fn artist_detail_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<ArtistDetailResponse>, AppError> {
    let detail = library::fetch_artist_detail(&state.pool, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(detail))
}

async fn library_overview_handler(
    State(state): State<AppState>,
) -> Result<Json<LibraryOverviewResponse>, AppError> {
    let overview = library::fetch_library_overview(&state.pool).await?;
    Ok(Json(overview))
}

async fn create_playlist_handler(
    State(state): State<AppState>,
    Json(payload): Json<CreatePlaylistRequest>,
) -> Result<(StatusCode, Json<PlaylistSummary>), AppError> {
    let created = library::create_playlist(&state.pool, payload).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn playlist_detail_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PlaylistDetailResponse>, AppError> {
    let detail = library::fetch_playlist_detail(&state.pool, &id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(detail))
}

async fn update_playlist_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<UpdatePlaylistRequest>,
) -> Result<Json<PlaylistSummary>, AppError> {
    let updated = library::update_playlist(&state.pool, &id, payload).await?;
    Ok(Json(updated))
}

async fn delete_playlist_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    library::delete_playlist(&state.pool, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add_playlist_track_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<AddPlaylistTrackRequest>,
) -> Result<StatusCode, AppError> {
    library::add_track_to_playlist(&state.pool, &id, &payload.track_id).await?;
    Ok(StatusCode::CREATED)
}

async fn remove_playlist_track_handler(
    State(state): State<AppState>,
    Path((id, position)): Path<(String, i64)>,
) -> Result<StatusCode, AppError> {
    library::remove_track_from_playlist(&state.pool, &id, position).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reorder_playlist_track_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(payload): Json<ReorderPlaylistRequest>,
) -> Result<StatusCode, AppError> {
    library::reorder_playlist_track(&state.pool, &id, payload.from_position, payload.to_position)
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn favorite_ids_handler(
    State(state): State<AppState>,
) -> Result<Json<Vec<String>>, AppError> {
    let ids = library::fetch_favorite_ids(&state.pool).await?;
    Ok(Json(ids))
}

async fn add_favorite_handler(
    State(state): State<AppState>,
    Path(track_id): Path<String>,
) -> Result<Json<FavoriteStatusResponse>, AppError> {
    let status = library::set_favorite(&state.pool, &track_id, true).await?;
    Ok(Json(status))
}

async fn remove_favorite_handler(
    State(state): State<AppState>,
    Path(track_id): Path<String>,
) -> Result<Json<FavoriteStatusResponse>, AppError> {
    let status = library::set_favorite(&state.pool, &track_id, false).await?;
    Ok(Json(status))
}

async fn clear_history_handler(State(state): State<AppState>) -> Result<StatusCode, AppError> {
    library::clear_play_history(&state.pool).await?;
    Ok(StatusCode::NO_CONTENT)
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
