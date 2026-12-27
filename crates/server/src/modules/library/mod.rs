//! Library & catalog module boundary (tracks, albums, artists, playlists, search).

pub mod seeder;

use pita_shared::model::{
    AlbumSummary, ArtistSummary, CatalogOverviewResponse, LicenseAttribution, PlaylistSummary,
    SourceType, TrackSummary,
};
use sqlx::{Row, SqlitePool};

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
        ORDER BY t.created_at DESC
        LIMIT 24
        "#,
    )
    .fetch_all(pool)
    .await?;

    let tracks = track_rows
        .into_iter()
        .map(|row| {
            let raw_source: String = row.get("source_type");
            let source_type = SourceType::parse(&raw_source).unwrap_or(SourceType::UserUpload);
            TrackSummary {
                id: row.get("id"),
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
            }
        })
        .collect();

    let album_rows = sqlx::query(
        r#"
        SELECT
            al.id,
            al.title,
            al.artist_id,
            a.name AS artist_name,
            al.release_year,
            al.cover_url
        FROM albums al
        INNER JOIN artists a ON a.id = al.artist_id
        ORDER BY al.created_at DESC
        LIMIT 12
        "#,
    )
    .fetch_all(pool)
    .await?;

    let albums = album_rows
        .into_iter()
        .map(|row| AlbumSummary {
            id: row.get("id"),
            title: row.get("title"),
            artist_id: row.get("artist_id"),
            artist_name: row.get("artist_name"),
            release_year: row.get("release_year"),
            cover_url: row.get("cover_url"),
        })
        .collect();

    let artist_rows = sqlx::query(
        r#"
        SELECT
            a.id,
            a.name,
            a.slug,
            COUNT(t.id) AS track_count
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
        SELECT
            p.id,
            p.title,
            p.description,
            COUNT(pt.track_id) AS track_count
        FROM playlists p
        LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
        WHERE p.is_public = 1
        GROUP BY p.id, p.title, p.description
        ORDER BY p.updated_at DESC
        LIMIT 12
        "#,
    )
    .fetch_all(pool)
    .await?;

    let playlists = playlist_rows
        .into_iter()
        .map(|row| PlaylistSummary {
            id: row.get("id"),
            title: row.get("title"),
            description: row.get("description"),
            track_count: row.get("track_count"),
        })
        .collect();

    Ok(CatalogOverviewResponse {
        tracks,
        albums,
        artists,
        playlists,
    })
}
