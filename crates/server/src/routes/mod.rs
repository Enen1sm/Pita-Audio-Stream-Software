use axum::Json;
use axum::Router;
use axum::body::Body;
use axum::extract::{DefaultBodyLimit, Multipart, Path, Query, State};
use axum::http::{HeaderMap, Request, StatusCode, header};
use axum::response::Response;
use axum::routing::{delete, get, post, put};
use pita_shared::model::{
    AddPlaylistTrackRequest, AlbumDetailResponse, ArtistDetailResponse, AuthResponse,
    AuthSessionResponse, CatalogOverviewResponse, CreatePlaylistRequest, FavoriteStatusResponse,
    HealthResponse, LibraryOverviewResponse, LoginRequest, MaterializeTrackRequest,
    PlaybackDescriptor, PlaylistDetailResponse, PlaylistSummary, ProviderId, RecordPlayRequest,
    RegisterRequest, ReorderPlaylistRequest, SearchResponse, TrackDetailResponse, TrackSummary,
    UpdatePlaylistRequest, UploadTrackResponse,
};
use serde::Deserialize;
use tower_http::cors::{Any, CorsLayer};
use tower_http::services::{ServeDir, ServeFile};
use tower_http::trace::TraceLayer;

use crate::AppState;
use crate::error::AppError;
use crate::modules::auth::{self, AuthUser, OptionalAuthUser};
use crate::modules::{library, player};

#[derive(Debug, Deserialize)]
struct SearchQueryParams {
    #[serde(default)]
    q: String,
    #[serde(default)]
    sources: Option<String>,
    #[serde(default)]
    include_youtube: bool,
}

/// Builds the Axum router with auth, API endpoints, multipart audio upload,
/// Range streaming, CORS, tracing, and SPA static serving.
pub fn build_router(state: AppState) -> Router {
    let upload_limit_bytes = (state.config.max_upload_bytes as usize).saturating_add(1_048_576);

    let api_router = Router::new()
        .route("/health", get(health_handler))
        .route("/auth/register", post(register_handler))
        .route("/auth/login", post(login_handler))
        .route("/auth/logout", post(logout_handler))
        .route("/auth/me", get(auth_me_handler))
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
        .route(
            "/tracks/upload",
            post(upload_track_handler).layer(DefaultBodyLimit::max(upload_limit_bytes)),
        )
        .route("/tracks/materialize", post(materialize_track_handler))
        .route(
            "/tracks/{id}",
            get(track_detail_handler).delete(delete_track_handler),
        )
        .route("/tracks/{id}/playback", get(track_playback_handler))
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

async fn register_handler(
    State(state): State<AppState>,
    Json(payload): Json<RegisterRequest>,
) -> Result<(StatusCode, HeaderMap, Json<AuthResponse>), AppError> {
    let (user, token) = auth::register_user(&state.pool, payload).await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        auth::build_session_cookie_header(&token, state.config.cookie_secure),
    );
    Ok((StatusCode::CREATED, headers, Json(AuthResponse { user })))
}

async fn login_handler(
    State(state): State<AppState>,
    Json(payload): Json<LoginRequest>,
) -> Result<(HeaderMap, Json<AuthResponse>), AppError> {
    let (user, token) = auth::login_user(&state.pool, payload).await?;
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        auth::build_session_cookie_header(&token, state.config.cookie_secure),
    );
    Ok((headers, Json(AuthResponse { user })))
}

async fn logout_handler(
    State(state): State<AppState>,
    req_headers: HeaderMap,
) -> Result<(StatusCode, HeaderMap), AppError> {
    if let Some(token) = auth::extract_session_token(&req_headers) {
        auth::logout_session(&state.pool, &token).await?;
    }
    let mut headers = HeaderMap::new();
    headers.insert(
        header::SET_COOKIE,
        auth::build_clear_cookie_header(state.config.cookie_secure),
    );
    Ok((StatusCode::NO_CONTENT, headers))
}

async fn auth_me_handler(OptionalAuthUser(user): OptionalAuthUser) -> Json<AuthSessionResponse> {
    Json(AuthSessionResponse {
        authenticated: user.is_some(),
        user,
    })
}

async fn catalog_overview_handler(
    State(state): State<AppState>,
) -> Result<Json<CatalogOverviewResponse>, AppError> {
    let overview = library::fetch_catalog_overview(&state.pool).await?;
    Ok(Json(overview))
}

async fn search_handler(
    State(state): State<AppState>,
    OptionalAuthUser(user): OptionalAuthUser,
    Query(params): Query<SearchQueryParams>,
) -> Result<Json<SearchResponse>, AppError> {
    let user_id = user.as_ref().map(|u| u.id.as_str());
    let selected_sources: Option<Vec<ProviderId>> = params
        .sources
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && !s.eq_ignore_ascii_case("all"))
        .map(|s| s.split(',').filter_map(ProviderId::parse).collect());

    let local_only = selected_sources
        .as_deref()
        .is_some_and(|list| list.len() == 1 && list[0] == ProviderId::Local);

    let mut res = library::search_catalog(&state.pool, &params.q, user_id).await?;
    let trimmed_q = params.q.trim();
    if trimmed_q.is_empty() {
        return Ok(Json(res));
    }

    if !local_only && state.config.online_providers_enabled {
        let (online_tracks, statuses) = state
            .providers
            .search_all(
                trimmed_q,
                selected_sources.as_deref(),
                params.include_youtube,
                8,
            )
            .await;
        res.tracks = online_tracks;
        res.provider_statuses = statuses;
    } else if local_only {
        res.provider_statuses = vec![pita_shared::model::ProviderStatus {
            provider: ProviderId::Local,
            enabled: true,
            ok: true,
            result_count: res.tracks.len(),
            message: None,
        }];
    }

    Ok(Json(res))
}

async fn materialize_track_handler(
    State(state): State<AppState>,
    Json(payload): Json<MaterializeTrackRequest>,
) -> Result<Json<TrackSummary>, AppError> {
    let saved = library::upsert_external_track(&state.pool, &payload.track).await?;
    Ok(Json(saved))
}

async fn track_playback_handler(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<PlaybackDescriptor>, AppError> {
    let descriptor = player::resolve_playback_for_track(&state.pool, &state.providers, &id).await?;
    Ok(Json(descriptor))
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
    AuthUser(user): AuthUser,
) -> Result<Json<LibraryOverviewResponse>, AppError> {
    let overview = library::fetch_library_overview(&state.pool, &user.id).await?;
    Ok(Json(overview))
}

async fn create_playlist_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Json(payload): Json<CreatePlaylistRequest>,
) -> Result<(StatusCode, Json<PlaylistSummary>), AppError> {
    let created = library::create_playlist(&state.pool, &user.id, payload).await?;
    Ok((StatusCode::CREATED, Json(created)))
}

async fn playlist_detail_handler(
    State(state): State<AppState>,
    OptionalAuthUser(user): OptionalAuthUser,
    Path(id): Path<String>,
) -> Result<Json<PlaylistDetailResponse>, AppError> {
    let user_id = user.as_ref().map(|u| u.id.as_str());
    let detail = library::fetch_playlist_detail(&state.pool, &id, user_id)
        .await?
        .ok_or(AppError::NotFound)?;
    Ok(Json(detail))
}

async fn update_playlist_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(payload): Json<UpdatePlaylistRequest>,
) -> Result<Json<PlaylistSummary>, AppError> {
    let updated = library::update_playlist(&state.pool, &user.id, &id, payload).await?;
    Ok(Json(updated))
}

async fn delete_playlist_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    library::delete_playlist(&state.pool, &user.id, &id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn add_playlist_track_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(payload): Json<AddPlaylistTrackRequest>,
) -> Result<StatusCode, AppError> {
    library::add_track_to_playlist(&state.pool, &user.id, &id, &payload.track_id).await?;
    Ok(StatusCode::CREATED)
}

async fn remove_playlist_track_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path((id, position)): Path<(String, i64)>,
) -> Result<StatusCode, AppError> {
    library::remove_track_from_playlist(&state.pool, &user.id, &id, position).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn reorder_playlist_track_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
    Json(payload): Json<ReorderPlaylistRequest>,
) -> Result<StatusCode, AppError> {
    library::reorder_playlist_track(
        &state.pool,
        &user.id,
        &id,
        payload.from_position,
        payload.to_position,
    )
    .await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn favorite_ids_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<Json<Vec<String>>, AppError> {
    let ids = library::fetch_favorite_ids(&state.pool, &user.id).await?;
    Ok(Json(ids))
}

async fn add_favorite_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(track_id): Path<String>,
) -> Result<Json<FavoriteStatusResponse>, AppError> {
    let status = library::set_favorite(&state.pool, &user.id, &track_id, true).await?;
    Ok(Json(status))
}

async fn remove_favorite_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(track_id): Path<String>,
) -> Result<Json<FavoriteStatusResponse>, AppError> {
    let status = library::set_favorite(&state.pool, &user.id, &track_id, false).await?;
    Ok(Json(status))
}

async fn clear_history_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
) -> Result<StatusCode, AppError> {
    library::clear_play_history(&state.pool, &user.id).await?;
    Ok(StatusCode::NO_CONTENT)
}

async fn upload_track_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    multipart: Multipart,
) -> Result<(StatusCode, Json<UploadTrackResponse>), AppError> {
    let uploaded =
        library::upload::handle_audio_upload(&state.pool, &state.config, &user.id, multipart)
            .await?;
    Ok((StatusCode::CREATED, Json(uploaded)))
}

async fn delete_track_handler(
    State(state): State<AppState>,
    AuthUser(user): AuthUser,
    Path(id): Path<String>,
) -> Result<StatusCode, AppError> {
    library::upload::delete_uploaded_track(&state.pool, &state.config, &user.id, &id).await?;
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
    OptionalAuthUser(user): OptionalAuthUser,
    Path(id): Path<String>,
    Json(payload): Json<RecordPlayRequest>,
) -> Result<StatusCode, AppError> {
    let user_id = user.as_ref().map(|u| u.id.as_str());
    player::record_play_event(&state.pool, user_id, &id, payload.played_ms).await?;
    Ok(StatusCode::NO_CONTENT)
}
