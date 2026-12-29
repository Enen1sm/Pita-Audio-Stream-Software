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
    pub is_public: bool,
    pub track_count: i64,
}

/// Detailed artist profile returned by `GET /api/artists/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtistDetail {
    pub id: String,
    pub name: String,
    pub slug: String,
    pub bio: Option<String>,
    pub track_count: i64,
}

/// Response returned by `GET /api/albums/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AlbumDetailResponse {
    pub album: AlbumSummary,
    pub tracks: Vec<TrackSummary>,
}

/// Response returned by `GET /api/artists/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArtistDetailResponse {
    pub artist: ArtistDetail,
    pub albums: Vec<AlbumSummary>,
    pub tracks: Vec<TrackSummary>,
}

/// Response returned by `GET /api/search?q=...`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SearchResponse {
    pub query: String,
    pub tracks: Vec<TrackSummary>,
    pub albums: Vec<AlbumSummary>,
    pub artists: Vec<ArtistSummary>,
    pub playlists: Vec<PlaylistSummary>,
}

/// Ordered entry inside a playlist detail response.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistTrackEntry {
    pub position: i64,
    pub track: TrackSummary,
}

/// Response returned by `GET /api/playlists/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlaylistDetailResponse {
    pub playlist: PlaylistSummary,
    pub tracks: Vec<PlaylistTrackEntry>,
}

/// Payload for `POST /api/playlists`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CreatePlaylistRequest {
    pub title: String,
    pub description: Option<String>,
    pub is_public: bool,
}

/// Payload for `PATCH /api/playlists/{id}`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UpdatePlaylistRequest {
    pub title: String,
    pub description: Option<String>,
    pub is_public: bool,
}

/// Payload for `POST /api/playlists/{id}/tracks`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddPlaylistTrackRequest {
    pub track_id: String,
}

/// Payload for `PUT /api/playlists/{id}/tracks/reorder` using 1-based current positions.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReorderPlaylistRequest {
    pub from_position: i64,
    pub to_position: i64,
}

/// Response returned when toggling or setting a track favorite.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FavoriteStatusResponse {
    pub track_id: String,
    pub is_favorite: bool,
}

/// Single entry in the listener's play history.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayHistoryEntry {
    pub id: String,
    pub track: TrackSummary,
    pub played_ms: i64,
    pub played_at: String,
}

/// Consolidated library payload returned by `GET /api/library`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LibraryOverviewResponse {
    pub playlists: Vec<PlaylistSummary>,
    pub favorites: Vec<TrackSummary>,
    pub history: Vec<PlayHistoryEntry>,
}

/// Public profile for an authenticated listener/uploader.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UserPublic {
    pub id: String,
    pub username: String,
    pub display_name: String,
}

/// Payload for `POST /api/auth/register`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterRequest {
    pub username: String,
    pub email: String,
    pub display_name: String,
    pub password: String,
}

/// Payload for `POST /api/auth/login` (`identifier` accepts username or email).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LoginRequest {
    pub identifier: String,
    pub password: String,
}

/// Response returned after successful registration or login.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthResponse {
    pub user: UserPublic,
}

/// Current listener session status returned by `GET /api/auth/me`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AuthSessionResponse {
    pub authenticated: bool,
    pub user: Option<UserPublic>,
}

/// Response returned after uploading an audio track via `POST /api/tracks/upload`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct UploadTrackResponse {
    pub track: TrackSummary,
    pub stream_url: String,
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
