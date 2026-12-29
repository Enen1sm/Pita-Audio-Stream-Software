use serde::{Deserialize, Serialize};

/// Origin type for an audio track stored or streamed in Pita.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum SourceType {
    UserUpload,
    CreativeCommons,
    ExternalStream,
    YoutubeEmbed,
}

impl SourceType {
    /// Returns the canonical database string representation.
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::UserUpload => "user_upload",
            Self::CreativeCommons => "creative_commons",
            Self::ExternalStream => "external_stream",
            Self::YoutubeEmbed => "youtube_embed",
        }
    }

    /// Parses a source type from a database or form string.
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            "user_upload" => Some(Self::UserUpload),
            "creative_commons" => Some(Self::CreativeCommons),
            "external_stream" => Some(Self::ExternalStream),
            "youtube_embed" => Some(Self::YoutubeEmbed),
            _ => None,
        }
    }
}

/// Canonical identifier of a music catalog provider.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProviderId {
    Local,
    Audius,
    Jamendo,
    InternetArchive,
    Youtube,
}

impl ProviderId {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::Local => "local",
            Self::Audius => "audius",
            Self::Jamendo => "jamendo",
            Self::InternetArchive => "internet_archive",
            Self::Youtube => "youtube",
        }
    }

    pub fn display_label(&self) -> &'static str {
        match self {
            Self::Local => "Lokal",
            Self::Audius => "Audius",
            Self::Jamendo => "Jamendo",
            Self::InternetArchive => "Archive",
            Self::Youtube => "YouTube",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "local" => Some(Self::Local),
            "audius" => Some(Self::Audius),
            "jamendo" => Some(Self::Jamendo),
            "internet_archive" | "archive" => Some(Self::InternetArchive),
            "youtube" => Some(Self::Youtube),
            _ => None,
        }
    }
}

/// How the frontend should play a track.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PlaybackKind {
    #[default]
    AudioStream,
    YoutubeEmbed,
}

impl PlaybackKind {
    pub fn as_str(&self) -> &'static str {
        match self {
            Self::AudioStream => "audio_stream",
            Self::YoutubeEmbed => "youtube_embed",
        }
    }

    pub fn parse(value: &str) -> Self {
        match value {
            "youtube_embed" => Self::YoutubeEmbed,
            _ => Self::AudioStream,
        }
    }
}

/// Attribution and original link preserved for every merged duplicate source.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TrackSourceLink {
    pub provider: ProviderId,
    pub external_id: String,
    pub origin_url: String,
    pub license_name: String,
    pub license_url: Option<String>,
    pub attribution_text: String,
    #[serde(default)]
    pub playback_kind: PlaybackKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream_url: Option<String>,
}

/// Resolved playback instruction returned by `GET /api/tracks/{id}/playback`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PlaybackDescriptor {
    AudioStream {
        url: String,
        #[serde(default, skip_serializing_if = "Option::is_none")]
        mime_type: Option<String>,
    },
    YoutubeEmbed {
        video_id: String,
        watch_url: String,
    },
}

/// Per-provider search health status returned alongside unified search results.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ProviderStatus {
    pub provider: ProviderId,
    pub enabled: bool,
    pub ok: bool,
    pub result_count: usize,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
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

/// Summary representation of a track for lists, search results, and queues.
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
    #[serde(default = "default_local_provider")]
    pub provider: ProviderId,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub external_id: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_url: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub artwork_url: Option<String>,
    #[serde(default)]
    pub playback_kind: PlaybackKind,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stream_url: Option<String>,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub sources: Vec<TrackSourceLink>,
}

fn default_local_provider() -> ProviderId {
    ProviderId::Local
}

/// Request payload to persist an online search result into `tracks` before favoriting or queueing in a playlist.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct MaterializeTrackRequest {
    pub track: TrackSummary,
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
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub provider_statuses: Vec<ProviderStatus>,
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
