use serde::{Deserialize, Serialize};

/// Origin type for an audio track stored in Pita.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    UserUpload,
    CreativeCommons,
}

impl SourceType {
    /// Returns the canonical database string representation.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UserUpload => "user_upload",
            Self::CreativeCommons => "creative_commons",
        }
    }

    /// Parses a source type from a database or form string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "user_upload" => Some(Self::UserUpload),
            "creative_commons" => Some(Self::CreativeCommons),
            _ => None,
        }
    }
}

/// Mandatory ownership or Creative Commons attribution metadata for every track.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LicenseAttribution {
    pub source_type: SourceType,
    pub license_name: String,
    pub license_url: Option<String>,
    pub attribution_text: String,
}

/// Summary representation of an artist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtistSummary {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub track_count: i64,
}

/// Summary representation of an album.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlbumSummary {
    pub id: String,
    pub title: String,
    pub artist_id: String,
    pub artist_name: String,
    pub release_year: Option<i64>,
    pub cover_url: Option<String>,
}

/// Summary representation of a track for lists and queues.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackSummary {
    pub id: String,
    pub title: String,
    pub artist_id: String,
    pub artist_name: String,
    pub album_id: Option<String>,
    pub album_title: Option<String>,
    pub duration_ms: i64,
    pub license: LicenseAttribution,
}

/// Summary representation of a user playlist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistSummary {
    pub id: String,
    pub title: String,
    pub description: Option<String>,
    pub track_count: i64,
}

/// Public profile for an authenticated listener/uploader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: String,
    pub username: String,
    pub display_name: String,
}

/// Overview payload returned by `GET /api/catalog/overview`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CatalogOverviewResponse {
    pub tracks: Vec<TrackSummary>,
    pub albums: Vec<AlbumSummary>,
    pub artists: Vec<ArtistSummary>,
    pub playlists: Vec<PlaylistSummary>,
}

/// Health check payload returned by `GET /api/health`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HealthResponse {
    pub status: String,
    pub app_name: String,
    pub version: String,
    pub track_count: i64,
}

/// Detailed track metadata including canonical stream URL.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackDetailResponse {
    pub track: TrackSummary,
    pub stream_url: String,
}

/// Payload to record a playback event in play history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecordPlayRequest {
    pub played_ms: i64,
}

/// Standard JSON error payload returned by backend endpoints.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ApiErrorResponse {
    pub code: String,
    pub message: String,
}
