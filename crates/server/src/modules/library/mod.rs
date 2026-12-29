//! Library & catalog module (tracks, albums, artists, playlists, favorites, history, search).

pub mod seeder;
pub mod upload;

use pita_shared::model::{
    AlbumDetailResponse, AlbumSummary, ArtistDetail, ArtistDetailResponse, ArtistSummary,
    CatalogOverviewResponse, CreatePlaylistRequest, FavoriteStatusResponse,
    LibraryOverviewResponse, LicenseAttribution, PlayHistoryEntry, PlaybackKind,
    PlaylistDetailResponse, PlaylistSummary, PlaylistTrackEntry, ProviderId, SearchResponse,
    SourceType, TrackSourceLink, TrackSummary, UpdatePlaylistRequest,
};
use pita_shared::validation::validate_playlist_title;
use sqlx::{Row, SqlitePool, sqlite::SqliteRow};
use uuid::Uuid;

use crate::error::AppError;

fn map_track_row(row: &SqliteRow) -> TrackSummary {
    let raw_source: String = row.get("source_type");
    let source_type = SourceType::parse(&raw_source).unwrap_or(SourceType::UserUpload);
    let provider_raw: String = row.get("provider");
    let provider = ProviderId::parse(&provider_raw).unwrap_or(ProviderId::Local);
    let playback_raw: String = row.get("playback_kind");
    let playback_kind = PlaybackKind::parse(&playback_raw);
    let id: String = row.get("id");
    let external_stream_url: Option<String> = row.get("external_stream_url");
    let stream_url = if provider == ProviderId::Local {
        Some(format!("/api/tracks/{id}/stream"))
    } else {
        external_stream_url
    };
    TrackSummary {
        id,
        title: row.get("title"),
        artist_id: row.get("artist_id"),
        artist_name: row.get("artist_name"),
        album_id: row.get("album_id"),
        album_title: row.get("album_title"),
        duration_ms: row.get("duration_ms"),
        license: LicenseAttribution {
            source_type,
            license_name: row.get("license_name"),
            license_url: row.get("license_url"),
            attribution_text: row.get("attribution_text"),
        },
        provider,
        external_id: row.get("external_id"),
        origin_url: row.get("origin_url"),
        artwork_url: row.get("artwork_url"),
        playback_kind,
        stream_url,
        sources: Vec::new(),
    }
}

fn map_album_row(row: &SqliteRow) -> AlbumSummary {
    AlbumSummary {
        id: row.get("id"),
        title: row.get("title"),
        artist_id: row.get("artist_id"),
        artist_name: row.get("artist_name"),
        release_year: row.get("release_year"),
        cover_url: row.get("cover_url"),
    }
}

fn map_playlist_row(row: &SqliteRow) -> PlaylistSummary {
    let is_public_int: i64 = row.get("is_public");
    PlaylistSummary {
        id: row.get("id"),
        title: row.get("title"),
        description: row.get("description"),
        is_public: is_public_int != 0,
        track_count: row.get("track_count"),
    }
}

fn escape_like_pattern(input: &str) -> String {
    let mut escaped = String::with_capacity(input.len() + 4);
    for ch in input.chars() {
        match ch {
            '\\' | '%' | '_' => {
                escaped.push('\\');
                escaped.push(ch);
            }
            other => escaped.push(other),
        }
    }
    format!("%{escaped}%")
}

/// Returns the total number of tracks stored in the library.
pub async fn count_tracks(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM tracks")
        .fetch_one(pool)
        .await?;
    Ok(count)
}

/// Fetches an overview of tracks, albums, artists, and public playlists for the home screen.
pub async fn fetch_catalog_overview(
    pool: &SqlitePool,
) -> Result<CatalogOverviewResponse, sqlx::Error> {
    let track_rows = sqlx::query(
        r#"
        SELECT
            t.id, t.title, t.artist_id, a.name AS artist_name,
            t.album_id, al.title AS album_title, t.duration_ms,
            t.source_type, t.license_name, t.license_url, t.attribution_text,
            t.provider, t.external_id, t.origin_url, t.artwork_url, t.playback_kind, t.external_stream_url
        FROM tracks t
        INNER JOIN artists a ON a.id = t.artist_id
        LEFT JOIN albums al ON al.id = t.album_id
        ORDER BY t.created_at DESC
        LIMIT 24
        "#,
    )
    .fetch_all(pool)
    .await?;

    let tracks = track_rows.iter().map(map_track_row).collect();

    let album_rows = sqlx::query(
        r#"
        SELECT al.id, al.title, al.artist_id, a.name AS artist_name, al.release_year, al.cover_url
        FROM albums al
        INNER JOIN artists a ON a.id = al.artist_id
        ORDER BY al.created_at DESC
        LIMIT 12
        "#,
    )
    .fetch_all(pool)
    .await?;

    let albums = album_rows.iter().map(map_album_row).collect();

    let artist_rows = sqlx::query(
        r#"
        SELECT a.id, a.name, a.slug, COUNT(t.id) AS track_count
        FROM artists a
        LEFT JOIN tracks t ON t.artist_id = a.id
        GROUP BY a.id, a.name, a.slug
        ORDER BY a.name ASC
        LIMIT 12
        "#,
    )
    .fetch_all(pool)
    .await?;

    let artists = artist_rows
        .into_iter()
        .map(|row| ArtistSummary {
            id: row.get("id"),
            name: row.get("name"),
            slug: row.get("slug"),
            track_count: row.get("track_count"),
        })
        .collect();

    let playlist_rows = sqlx::query(
        r#"
        SELECT p.id, p.title, p.description, p.is_public, COUNT(pt.track_id) AS track_count
        FROM playlists p
        LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
        WHERE p.is_public = 1
        GROUP BY p.id, p.title, p.description, p.is_public
        ORDER BY p.updated_at DESC
        LIMIT 12
        "#,
    )
    .fetch_all(pool)
    .await?;

    let playlists = playlist_rows.iter().map(map_playlist_row).collect();

    Ok(CatalogOverviewResponse {
        tracks,
        albums,
        artists,
        playlists,
    })
}

/// Searches across tracks, albums, artists, and playlists using case-insensitive LIKE matching.
pub async fn search_catalog(
    pool: &SqlitePool,
    raw_query: &str,
    user_id: Option<&str>,
) -> Result<SearchResponse, AppError> {
    let trimmed = raw_query.trim().to_string();
    if trimmed.is_empty() {
        return Ok(SearchResponse {
            query: String::new(),
            tracks: Vec::new(),
            albums: Vec::new(),
            artists: Vec::new(),
            playlists: Vec::new(),
            provider_statuses: Vec::new(),
        });
    }

    let pattern = escape_like_pattern(&trimmed);

    let track_rows = sqlx::query(
        r#"
        SELECT
            t.id, t.title, t.artist_id, a.name AS artist_name,
            t.album_id, al.title AS album_title, t.duration_ms,
            t.source_type, t.license_name, t.license_url, t.attribution_text,
            t.provider, t.external_id, t.origin_url, t.artwork_url, t.playback_kind, t.external_stream_url
        FROM tracks t
        INNER JOIN artists a ON a.id = t.artist_id
        LEFT JOIN albums al ON al.id = t.album_id
        WHERE t.title LIKE ?1 ESCAPE '\'
           OR a.name LIKE ?1 ESCAPE '\'
           OR COALESCE(al.title, '') LIKE ?1 ESCAPE '\'
           OR t.license_name LIKE ?1 ESCAPE '\'
        ORDER BY t.title ASC
        LIMIT 30
        "#,
    )
    .bind(&pattern)
    .fetch_all(pool)
    .await?;

    let album_rows = sqlx::query(
        r#"
        SELECT al.id, al.title, al.artist_id, a.name AS artist_name, al.release_year, al.cover_url
        FROM albums al
        INNER JOIN artists a ON a.id = al.artist_id
        WHERE al.title LIKE ?1 ESCAPE '\' OR a.name LIKE ?1 ESCAPE '\'
        ORDER BY al.title ASC
        LIMIT 20
        "#,
    )
    .bind(&pattern)
    .fetch_all(pool)
    .await?;

    let artist_rows = sqlx::query(
        r#"
        SELECT a.id, a.name, a.slug, COUNT(t.id) AS track_count
        FROM artists a
        LEFT JOIN tracks t ON t.artist_id = a.id
        WHERE a.name LIKE ?1 ESCAPE '\'
        GROUP BY a.id, a.name, a.slug
        ORDER BY a.name ASC
        LIMIT 20
        "#,
    )
    .bind(&pattern)
    .fetch_all(pool)
    .await?;

    let playlist_rows = sqlx::query(
        r#"
        SELECT p.id, p.title, p.description, p.is_public, COUNT(pt.track_id) AS track_count
        FROM playlists p
        LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
        WHERE (p.is_public = 1 OR (?2 IS NOT NULL AND p.owner_id = ?2))
          AND (p.title LIKE ?1 ESCAPE '\' OR COALESCE(p.description, '') LIKE ?1 ESCAPE '\')
        GROUP BY p.id, p.title, p.description, p.is_public
        ORDER BY p.updated_at DESC
        LIMIT 20
        "#,
    )
    .bind(&pattern)
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    Ok(SearchResponse {
        query: trimmed,
        tracks: track_rows.iter().map(map_track_row).collect(),
        albums: album_rows.iter().map(map_album_row).collect(),
        artists: artist_rows
            .into_iter()
            .map(|row| ArtistSummary {
                id: row.get("id"),
                name: row.get("name"),
                slug: row.get("slug"),
                track_count: row.get("track_count"),
            })
            .collect(),
        playlists: playlist_rows.iter().map(map_playlist_row).collect(),
        provider_statuses: Vec::new(),
    })
}

/// Fetches album details and its ordered tracks.
pub async fn fetch_album_detail(
    pool: &SqlitePool,
    album_id: &str,
) -> Result<Option<AlbumDetailResponse>, sqlx::Error> {
    let album_row = sqlx::query(
        r#"
        SELECT al.id, al.title, al.artist_id, a.name AS artist_name, al.release_year, al.cover_url
        FROM albums al
        INNER JOIN artists a ON a.id = al.artist_id
        WHERE al.id = ?1
        "#,
    )
    .bind(album_id)
    .fetch_optional(pool)
    .await?;

    let Some(album_row) = album_row else {
        return Ok(None);
    };
    let album = map_album_row(&album_row);

    let track_rows = sqlx::query(
        r#"
        SELECT
            t.id, t.title, t.artist_id, a.name AS artist_name,
            t.album_id, al.title AS album_title, t.duration_ms,
            t.source_type, t.license_name, t.license_url, t.attribution_text,
            t.provider, t.external_id, t.origin_url, t.artwork_url, t.playback_kind, t.external_stream_url
        FROM tracks t
        INNER JOIN artists a ON a.id = t.artist_id
        LEFT JOIN albums al ON al.id = t.album_id
        WHERE t.album_id = ?1
        ORDER BY COALESCE(t.track_number, 9999) ASC, t.title ASC
        "#,
    )
    .bind(album_id)
    .fetch_all(pool)
    .await?;

    Ok(Some(AlbumDetailResponse {
        album,
        tracks: track_rows.iter().map(map_track_row).collect(),
    }))
}

/// Fetches artist details, albums, and tracks.
pub async fn fetch_artist_detail(
    pool: &SqlitePool,
    artist_id: &str,
) -> Result<Option<ArtistDetailResponse>, sqlx::Error> {
    let artist_row = sqlx::query(
        r#"
        SELECT a.id, a.name, a.slug, a.bio, COUNT(t.id) AS track_count
        FROM artists a
        LEFT JOIN tracks t ON t.artist_id = a.id
        WHERE a.id = ?1
        GROUP BY a.id, a.name, a.slug, a.bio
        "#,
    )
    .bind(artist_id)
    .fetch_optional(pool)
    .await?;

    let Some(row) = artist_row else {
        return Ok(None);
    };
    let artist = ArtistDetail {
        id: row.get("id"),
        name: row.get("name"),
        slug: row.get("slug"),
        bio: row.get("bio"),
        track_count: row.get("track_count"),
    };

    let album_rows = sqlx::query(
        r#"
        SELECT al.id, al.title, al.artist_id, a.name AS artist_name, al.release_year, al.cover_url
        FROM albums al
        INNER JOIN artists a ON a.id = al.artist_id
        WHERE al.artist_id = ?1
        ORDER BY COALESCE(al.release_year, 0) DESC, al.title ASC
        "#,
    )
    .bind(artist_id)
    .fetch_all(pool)
    .await?;

    let track_rows = sqlx::query(
        r#"
        SELECT
            t.id, t.title, t.artist_id, a.name AS artist_name,
            t.album_id, al.title AS album_title, t.duration_ms,
            t.source_type, t.license_name, t.license_url, t.attribution_text,
            t.provider, t.external_id, t.origin_url, t.artwork_url, t.playback_kind, t.external_stream_url
        FROM tracks t
        INNER JOIN artists a ON a.id = t.artist_id
        LEFT JOIN albums al ON al.id = t.album_id
        WHERE t.artist_id = ?1
        ORDER BY t.created_at DESC
        "#,
    )
    .bind(artist_id)
    .fetch_all(pool)
    .await?;

    Ok(Some(ArtistDetailResponse {
        artist,
        albums: album_rows.iter().map(map_album_row).collect(),
        tracks: track_rows.iter().map(map_track_row).collect(),
    }))
}

/// Fetches the authenticated listener's playlists, favorites, and recent play history.
pub async fn fetch_library_overview(
    pool: &SqlitePool,
    user_id: &str,
) -> Result<LibraryOverviewResponse, AppError> {
    let playlist_rows = sqlx::query(
        r#"
        SELECT p.id, p.title, p.description, p.is_public, COUNT(pt.track_id) AS track_count
        FROM playlists p
        LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
        WHERE p.owner_id = ?1
        GROUP BY p.id, p.title, p.description, p.is_public
        ORDER BY p.updated_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let fav_rows = sqlx::query(
        r#"
        SELECT
            t.id, t.title, t.artist_id, a.name AS artist_name,
            t.album_id, al.title AS album_title, t.duration_ms,
            t.source_type, t.license_name, t.license_url, t.attribution_text,
            t.provider, t.external_id, t.origin_url, t.artwork_url, t.playback_kind, t.external_stream_url
        FROM favorites f
        INNER JOIN tracks t ON t.id = f.track_id
        INNER JOIN artists a ON a.id = t.artist_id
        LEFT JOIN albums al ON al.id = t.album_id
        WHERE f.user_id = ?1
        ORDER BY f.created_at DESC
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let history_rows = sqlx::query(
        r#"
        SELECT
            ph.id AS history_id, ph.played_ms, ph.played_at,
            t.id, t.title, t.artist_id, a.name AS artist_name,
            t.album_id, al.title AS album_title, t.duration_ms,
            t.source_type, t.license_name, t.license_url, t.attribution_text,
            t.provider, t.external_id, t.origin_url, t.artwork_url, t.playback_kind, t.external_stream_url
        FROM play_history ph
        INNER JOIN tracks t ON t.id = ph.track_id
        INNER JOIN artists a ON a.id = t.artist_id
        LEFT JOIN albums al ON al.id = t.album_id
        WHERE ph.user_id = ?1
        ORDER BY ph.played_at DESC
        LIMIT 50
        "#,
    )
    .bind(user_id)
    .fetch_all(pool)
    .await?;

    let history = history_rows
        .iter()
        .map(|row| PlayHistoryEntry {
            id: row.get("history_id"),
            track: map_track_row(row),
            played_ms: row.get("played_ms"),
            played_at: row.get("played_at"),
        })
        .collect();

    Ok(LibraryOverviewResponse {
        playlists: playlist_rows.iter().map(map_playlist_row).collect(),
        favorites: fav_rows.iter().map(map_track_row).collect(),
        history,
    })
}

/// Creates a new playlist owned by `user_id`.
pub async fn create_playlist(
    pool: &SqlitePool,
    user_id: &str,
    req: CreatePlaylistRequest,
) -> Result<PlaylistSummary, AppError> {
    let title =
        validate_playlist_title(&req.title).map_err(|err| AppError::BadRequest(err.to_string()))?;
    let description = req
        .description
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty());
    let id = Uuid::new_v4().to_string();
    let is_public_int = if req.is_public { 1_i64 } else { 0_i64 };

    sqlx::query(
        r#"
        INSERT INTO playlists (id, owner_id, title, description, is_public)
        VALUES (?1, ?2, ?3, ?4, ?5)
        "#,
    )
    .bind(&id)
    .bind(user_id)
    .bind(&title)
    .bind(&description)
    .bind(is_public_int)
    .execute(pool)
    .await?;

    Ok(PlaylistSummary {
        id,
        title,
        description,
        is_public: req.is_public,
        track_count: 0,
    })
}

/// Fetches a playlist and its ordered tracks if public or owned by `user_id`.
pub async fn fetch_playlist_detail(
    pool: &SqlitePool,
    playlist_id: &str,
    user_id: Option<&str>,
) -> Result<Option<PlaylistDetailResponse>, AppError> {
    let row = sqlx::query(
        r#"
        SELECT p.id, p.title, p.description, p.is_public, COUNT(pt.track_id) AS track_count
        FROM playlists p
        LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
        WHERE p.id = ?1 AND (p.is_public = 1 OR (?2 IS NOT NULL AND p.owner_id = ?2))
        GROUP BY p.id, p.title, p.description, p.is_public
        "#,
    )
    .bind(playlist_id)
    .bind(user_id)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Ok(None);
    };
    let playlist = map_playlist_row(&row);

    let track_rows = sqlx::query(
        r#"
        SELECT
            pt.position,
            t.id, t.title, t.artist_id, a.name AS artist_name,
            t.album_id, al.title AS album_title, t.duration_ms,
            t.source_type, t.license_name, t.license_url, t.attribution_text,
            t.provider, t.external_id, t.origin_url, t.artwork_url, t.playback_kind, t.external_stream_url
        FROM playlist_tracks pt
        INNER JOIN tracks t ON t.id = pt.track_id
        INNER JOIN artists a ON a.id = t.artist_id
        LEFT JOIN albums al ON al.id = t.album_id
        WHERE pt.playlist_id = ?1
        ORDER BY pt.position ASC
        "#,
    )
    .bind(playlist_id)
    .fetch_all(pool)
    .await?;

    let tracks = track_rows
        .iter()
        .map(|r| PlaylistTrackEntry {
            position: r.get("position"),
            track: map_track_row(r),
        })
        .collect();

    Ok(Some(PlaylistDetailResponse { playlist, tracks }))
}

/// Updates playlist title, description, and public visibility if owned by `user_id`.
pub async fn update_playlist(
    pool: &SqlitePool,
    user_id: &str,
    playlist_id: &str,
    req: UpdatePlaylistRequest,
) -> Result<PlaylistSummary, AppError> {
    let title =
        validate_playlist_title(&req.title).map_err(|err| AppError::BadRequest(err.to_string()))?;
    let description = req
        .description
        .map(|d| d.trim().to_string())
        .filter(|d| !d.is_empty());
    let is_public_int = if req.is_public { 1_i64 } else { 0_i64 };

    let res = sqlx::query(
        r#"
        UPDATE playlists
        SET title = ?1, description = ?2, is_public = ?3,
            updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
        WHERE id = ?4 AND owner_id = ?5
        "#,
    )
    .bind(&title)
    .bind(&description)
    .bind(is_public_int)
    .bind(playlist_id)
    .bind(user_id)
    .execute(pool)
    .await?;

    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    let (track_count,): (i64,) =
        sqlx::query_as("SELECT COUNT(*) FROM playlist_tracks WHERE playlist_id = ?1")
            .bind(playlist_id)
            .fetch_one(pool)
            .await?;

    Ok(PlaylistSummary {
        id: playlist_id.to_string(),
        title,
        description,
        is_public: req.is_public,
        track_count,
    })
}

/// Deletes a playlist owned by `user_id`.
pub async fn delete_playlist(
    pool: &SqlitePool,
    user_id: &str,
    playlist_id: &str,
) -> Result<(), AppError> {
    let res = sqlx::query("DELETE FROM playlists WHERE id = ?1 AND owner_id = ?2")
        .bind(playlist_id)
        .bind(user_id)
        .execute(pool)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }
    Ok(())
}

/// Appends a track to the end of a playlist owned by `user_id`.
pub async fn add_track_to_playlist(
    pool: &SqlitePool,
    user_id: &str,
    playlist_id: &str,
    track_id: &str,
) -> Result<(), AppError> {
    let owned: Option<(String,)> =
        sqlx::query_as("SELECT id FROM playlists WHERE id = ?1 AND owner_id = ?2")
            .bind(playlist_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if owned.is_none() {
        return Err(AppError::NotFound);
    }

    let track_exists: Option<(String,)> = sqlx::query_as("SELECT id FROM tracks WHERE id = ?1")
        .bind(track_id)
        .fetch_optional(pool)
        .await?;
    if track_exists.is_none() {
        return Err(AppError::NotFound);
    }

    let mut tx = pool.begin().await?;
    let (max_pos,): (Option<i64>,) =
        sqlx::query_as("SELECT MAX(position) FROM playlist_tracks WHERE playlist_id = ?1")
            .bind(playlist_id)
            .fetch_one(&mut *tx)
            .await?;
    let next_pos = max_pos.unwrap_or(0) + 1;

    sqlx::query(
        "INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
    )
    .bind(playlist_id)
    .bind(track_id)
    .bind(next_pos)
    .execute(&mut *tx)
    .await?;

    sqlx::query(
        "UPDATE playlists SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?1",
    )
    .bind(playlist_id)
    .execute(&mut *tx)
    .await?;

    tx.commit().await?;
    Ok(())
}

/// Removes a track at `position` from a playlist owned by `user_id` and compacts positions.
pub async fn remove_track_from_playlist(
    pool: &SqlitePool,
    user_id: &str,
    playlist_id: &str,
    position: i64,
) -> Result<(), AppError> {
    let owned: Option<(String,)> =
        sqlx::query_as("SELECT id FROM playlists WHERE id = ?1 AND owner_id = ?2")
            .bind(playlist_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if owned.is_none() {
        return Err(AppError::NotFound);
    }

    let mut tx = pool.begin().await?;
    let res = sqlx::query("DELETE FROM playlist_tracks WHERE playlist_id = ?1 AND position = ?2")
        .bind(playlist_id)
        .bind(position)
        .execute(&mut *tx)
        .await?;
    if res.rows_affected() == 0 {
        return Err(AppError::NotFound);
    }

    let remaining: Vec<(String, i64)> = sqlx::query_as(
        "SELECT track_id, position FROM playlist_tracks WHERE playlist_id = ?1 ORDER BY position ASC",
    )
    .bind(playlist_id)
    .fetch_all(&mut *tx)
    .await?;

    resequence_playlist_tracks(&mut tx, playlist_id, &remaining).await?;
    tx.commit().await?;
    Ok(())
}

/// Moves a track from `from_position` to `to_position` inside a playlist owned by `user_id`.
pub async fn reorder_playlist_track(
    pool: &SqlitePool,
    user_id: &str,
    playlist_id: &str,
    from_position: i64,
    to_position: i64,
) -> Result<(), AppError> {
    let owned: Option<(String,)> =
        sqlx::query_as("SELECT id FROM playlists WHERE id = ?1 AND owner_id = ?2")
            .bind(playlist_id)
            .bind(user_id)
            .fetch_optional(pool)
            .await?;
    if owned.is_none() {
        return Err(AppError::NotFound);
    }

    let mut tx = pool.begin().await?;
    let mut rows: Vec<(String, i64)> = sqlx::query_as(
        "SELECT track_id, position FROM playlist_tracks WHERE playlist_id = ?1 ORDER BY position ASC",
    )
    .bind(playlist_id)
    .fetch_all(&mut *tx)
    .await?;

    let Some(from_idx) = rows.iter().position(|(_, pos)| *pos == from_position) else {
        return Err(AppError::BadRequest(
            "Posisi lagu asal tidak ditemukan".to_string(),
        ));
    };
    let len = rows.len() as i64;
    if to_position < 1 || to_position > len {
        return Err(AppError::BadRequest(
            "Posisi tujuan di luar batas daftar lagu".to_string(),
        ));
    }

    let item = rows.remove(from_idx);
    rows.insert((to_position - 1) as usize, item);

    resequence_playlist_tracks(&mut tx, playlist_id, &rows).await?;
    tx.commit().await?;
    Ok(())
}

async fn resequence_playlist_tracks(
    tx: &mut sqlx::Transaction<'_, sqlx::Sqlite>,
    playlist_id: &str,
    ordered_rows: &[(String, i64)],
) -> Result<(), sqlx::Error> {
    sqlx::query("DELETE FROM playlist_tracks WHERE playlist_id = ?1")
        .bind(playlist_id)
        .execute(&mut **tx)
        .await?;

    for (idx, (track_id, _old_pos)) in ordered_rows.iter().enumerate() {
        sqlx::query(
            "INSERT INTO playlist_tracks (playlist_id, track_id, position) VALUES (?1, ?2, ?3)",
        )
        .bind(playlist_id)
        .bind(track_id)
        .bind((idx + 1) as i64)
        .execute(&mut **tx)
        .await?;
    }

    sqlx::query(
        "UPDATE playlists SET updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now') WHERE id = ?1",
    )
    .bind(playlist_id)
    .execute(&mut **tx)
    .await?;

    Ok(())
}

/// Returns all favorited track IDs for `user_id`.
pub async fn fetch_favorite_ids(pool: &SqlitePool, user_id: &str) -> Result<Vec<String>, AppError> {
    let rows: Vec<(String,)> = sqlx::query_as("SELECT track_id FROM favorites WHERE user_id = ?1")
        .bind(user_id)
        .fetch_all(pool)
        .await?;
    Ok(rows.into_iter().map(|(id,)| id).collect())
}

/// Marks or unmarks a track as favorite for `user_id`.
pub async fn set_favorite(
    pool: &SqlitePool,
    user_id: &str,
    track_id: &str,
    favorite: bool,
) -> Result<FavoriteStatusResponse, AppError> {
    let exists: Option<(String,)> = sqlx::query_as("SELECT id FROM tracks WHERE id = ?1")
        .bind(track_id)
        .fetch_optional(pool)
        .await?;
    if exists.is_none() {
        return Err(AppError::NotFound);
    }

    if favorite {
        sqlx::query("INSERT OR IGNORE INTO favorites (user_id, track_id) VALUES (?1, ?2)")
            .bind(user_id)
            .bind(track_id)
            .execute(pool)
            .await?;
    } else {
        sqlx::query("DELETE FROM favorites WHERE user_id = ?1 AND track_id = ?2")
            .bind(user_id)
            .bind(track_id)
            .execute(pool)
            .await?;
    }

    Ok(FavoriteStatusResponse {
        track_id: track_id.to_string(),
        is_favorite: favorite,
    })
}

/// Clears play history entries belonging to `user_id`.
pub async fn clear_play_history(pool: &SqlitePool, user_id: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM play_history WHERE user_id = ?1")
        .bind(user_id)
        .execute(pool)
        .await?;
    Ok(())
}

/// Persists an external online track (and all merged `track_sources`) idempotently into `tracks`
/// so playlists, favorites, and play history can reference tracks from all 5 providers uniformly.
pub async fn upsert_external_track(
    pool: &SqlitePool,
    track: &TrackSummary,
) -> Result<TrackSummary, AppError> {
    if track.provider == ProviderId::Local {
        return Ok(track.clone());
    }
    let ext_id = track
        .external_id
        .as_deref()
        .filter(|s| !s.trim().is_empty())
        .ok_or_else(|| AppError::BadRequest("ID eksternal lagu tidak tersedia".to_string()))?;

    let mut tx = pool.begin().await?;

    let existing: Option<(String, String)> = sqlx::query_as(
        "SELECT id, artist_id FROM tracks WHERE provider = ?1 AND external_id = ?2 LIMIT 1",
    )
    .bind(track.provider.as_str())
    .bind(ext_id)
    .fetch_optional(&mut *tx)
    .await?;

    let (track_id, artist_id) = if let Some((tid, aid)) = existing {
        (tid, aid)
    } else {
        let artist_name = if track.artist_name.trim().is_empty() {
            track.provider.display_label().to_string()
        } else {
            track.artist_name.trim().to_string()
        };
        let found_artist: Option<(String,)> =
            sqlx::query_as("SELECT id FROM artists WHERE lower(name) = lower(?1) LIMIT 1")
                .bind(&artist_name)
                .fetch_optional(&mut *tx)
                .await?;
        let aid = if let Some((existing_aid,)) = found_artist {
            existing_aid
        } else {
            let new_aid = Uuid::new_v4().to_string();
            let slug = format!("{}-{}", track.provider.as_str(), &new_aid[..8]);
            sqlx::query("INSERT INTO artists (id, name, slug) VALUES (?1, ?2, ?3)")
                .bind(&new_aid)
                .bind(&artist_name)
                .bind(&slug)
                .execute(&mut *tx)
                .await?;
            new_aid
        };

        let tid = format!("{}:{ext_id}", track.provider.as_str());
        let mime_type = match track.playback_kind {
            PlaybackKind::YoutubeEmbed => "video/youtube",
            PlaybackKind::AudioStream => "audio/mpeg",
        };
        let source_type = match track.playback_kind {
            PlaybackKind::YoutubeEmbed => SourceType::YoutubeEmbed,
            PlaybackKind::AudioStream => match track.license.source_type {
                SourceType::CreativeCommons => SourceType::CreativeCommons,
                _ => SourceType::ExternalStream,
            },
        };
        let origin_url = track
            .origin_url
            .clone()
            .unwrap_or_else(|| format!("/api/tracks/{tid}/playback"));

        sqlx::query(
            r#"
            INSERT INTO tracks (
                id, title, artist_id, album_id, uploader_id, track_number,
                duration_ms, audio_path, mime_type, file_size_bytes,
                source_type, license_name, license_url, attribution_text,
                provider, external_id, origin_url, artwork_url, playback_kind, external_stream_url
            )
            VALUES (?1, ?2, ?3, NULL, NULL, NULL, ?4, ?5, ?6, 0, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16)
            "#,
        )
        .bind(&tid)
        .bind(track.title.trim())
        .bind(&aid)
        .bind(track.duration_ms.max(0))
        .bind(&origin_url)
        .bind(mime_type)
        .bind(source_type.as_str())
        .bind(track.license.license_name.trim())
        .bind(&track.license.license_url)
        .bind(track.license.attribution_text.trim())
        .bind(track.provider.as_str())
        .bind(ext_id)
        .bind(&origin_url)
        .bind(&track.artwork_url)
        .bind(track.playback_kind.as_str())
        .bind(&track.stream_url)
        .execute(&mut *tx)
        .await?;

        (tid, aid)
    };

    for src in &track.sources {
        let src_id = Uuid::new_v4().to_string();
        sqlx::query(
            r#"
            INSERT OR IGNORE INTO track_sources (
                id, track_id, provider, external_id, origin_url,
                license_name, license_url, attribution_text
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
            "#,
        )
        .bind(src_id)
        .bind(&track_id)
        .bind(src.provider.as_str())
        .bind(&src.external_id)
        .bind(&src.origin_url)
        .bind(&src.license_name)
        .bind(&src.license_url)
        .bind(&src.attribution_text)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    let mut stored = track.clone();
    stored.id = track_id;
    stored.artist_id = artist_id;
    Ok(stored)
}

/// Fetches merged source links recorded for a persisted track.
pub async fn fetch_track_sources(
    pool: &SqlitePool,
    track_id: &str,
) -> Result<Vec<TrackSourceLink>, sqlx::Error> {
    let rows = sqlx::query(
        r#"
        SELECT provider, external_id, origin_url, license_name, license_url, attribution_text
        FROM track_sources
        WHERE track_id = ?1
        "#,
    )
    .bind(track_id)
    .fetch_all(pool)
    .await?;

    Ok(rows
        .into_iter()
        .map(|r| {
            let prov_raw: String = r.get("provider");
            let provider = ProviderId::parse(&prov_raw).unwrap_or(ProviderId::Local);
            let playback_kind = if provider == ProviderId::Youtube {
                PlaybackKind::YoutubeEmbed
            } else {
                PlaybackKind::AudioStream
            };
            TrackSourceLink {
                provider,
                external_id: r.get("external_id"),
                origin_url: r.get("origin_url"),
                license_name: r.get("license_name"),
                license_url: r.get("license_url"),
                attribution_text: r.get("attribution_text"),
                playback_kind,
                stream_url: None,
            }
        })
        .collect())
}
