//! Player & HTTP Range streaming module (`206 Partial Content`, track detail, play history).

use axum::body::Body;
use axum::http::{HeaderValue, Request, header};
use axum::response::Response;
use pita_shared::model::{LicenseAttribution, SourceType, TrackDetailResponse, TrackSummary};
use sqlx::{Row, SqlitePool};
use tower::ServiceExt;
use tower_http::services::ServeFile;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::error::AppError;
use crate::modules::{auth, storage};

struct TrackStorageMeta {
    audio_path: String,
    mime_type: String,
}

async fn fetch_track_storage_meta(
    pool: &SqlitePool,
    track_id: &str,
) -> Result<Option<TrackStorageMeta>, sqlx::Error> {
    let row = sqlx::query("SELECT audio_path, mime_type FROM tracks WHERE id = ?1")
        .bind(track_id)
        .fetch_optional(pool)
        .await?;

    Ok(row.map(|r| TrackStorageMeta {
        audio_path: r.get("audio_path"),
        mime_type: r.get("mime_type"),
    }))
}

/// Fetches detailed metadata and stream URL for a single track.
pub async fn fetch_track_detail(
    pool: &SqlitePool,
    track_id: &str,
) -> Result<Option<TrackDetailResponse>, sqlx::Error> {
    let row = sqlx::query(
        r#"
        SELECT
            t.id,
            t.title,
            t.artist_id,
            a.name AS artist_name,
            t.album_id,
            al.title AS album_title,
            t.duration_ms,
            t.source_type,
            t.license_name,
            t.license_url,
            t.attribution_text
        FROM tracks t
        INNER JOIN artists a ON a.id = t.artist_id
        LEFT JOIN albums al ON al.id = t.album_id
        WHERE t.id = ?1
        "#,
    )
    .bind(track_id)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| {
        let raw_source: String = r.get("source_type");
        let source_type = SourceType::parse(&raw_source).unwrap_or(SourceType::UserUpload);
        let id: String = r.get("id");
        let stream_url = format!("/api/tracks/{id}/stream");
        TrackDetailResponse {
            track: TrackSummary {
                id,
                title: r.get("title"),
                artist_id: r.get("artist_id"),
                artist_name: r.get("artist_name"),
                album_id: r.get("album_id"),
                album_title: r.get("album_title"),
                duration_ms: r.get("duration_ms"),
                license: LicenseAttribution {
                    source_type,
                    license_name: r.get("license_name"),
                    license_url: r.get("license_url"),
                    attribution_text: r.get("attribution_text"),
                },
            },
            stream_url,
        }
    }))
}

/// Streams a track audio file with full HTTP Range (`206 Partial Content`) support.
pub async fn stream_track_with_range(
    pool: &SqlitePool,
    config: &AppConfig,
    track_id: &str,
    req: Request<Body>,
) -> Result<Response, AppError> {
    let meta = fetch_track_storage_meta(pool, track_id)
        .await?
        .ok_or(AppError::NotFound)?;

    let safe_path = storage::resolve_safe_audio_path(&config.audio_dir, &meta.audio_path)
        .ok_or(AppError::NotFound)?;

    if !tokio::fs::try_exists(&safe_path).await.unwrap_or(false) {
        return Err(AppError::NotFound);
    }

    let serve = ServeFile::new(&safe_path);
    let mut res = serve
        .oneshot(req)
        .await
        .map_err(|err| AppError::Internal(format!("Gagal melayani aliran audio: {err}")))?;

    if let Ok(ct) = HeaderValue::from_str(&meta.mime_type) {
        res.headers_mut().insert(header::CONTENT_TYPE, ct);
    }
    res.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=3600"),
    );

    Ok(res.map(Body::new))
}

/// Records a playback event in `play_history`.
pub async fn record_play_event(
    pool: &SqlitePool,
    track_id: &str,
    played_ms: i64,
) -> Result<(), AppError> {
    let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM tracks WHERE id = ?1")
        .bind(track_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound);
    }

    let user_id = auth::resolve_active_user_id(pool).await?;
    let id = Uuid::new_v4().to_string();
    sqlx::query(
        "INSERT INTO play_history (id, user_id, track_id, played_ms) VALUES (?1, ?2, ?3, ?4)",
    )
    .bind(id)
    .bind(user_id)
    .bind(track_id)
    .bind(played_ms.max(0))
    .execute(pool)
    .await?;

    Ok(())
}
