//! Multi-source online music provider boundary (`Local`, `Audius`, `Jamendo`, `Internet Archive`, `YouTube`).

pub mod audius;
pub mod internet_archive;
pub mod jamendo;
pub mod local;
pub mod registry;
pub mod youtube;

use std::future::Future;
use std::pin::Pin;

use pita_shared::model::{PlaybackDescriptor, ProviderId, TrackSummary};
use thiserror::Error;

/// Boxed `Send` future so `MusicProvider` is dyn-compatible without extra macro crates.
pub type ProviderFuture<'a, T> =
    Pin<Box<dyn Future<Output = Result<T, ProviderError>> + Send + 'a>>;

/// Structured error returned by catalog providers.
#[derive(Debug, Error)]
pub enum ProviderError {
    #[error("Provider tidak aktif atau API key belum dikonfigurasi")]
    Disabled,
    #[error("Batas kuota atau rate limit provider tercapai")]
    RateLimited,
    #[error("Batas waktu permintaan provider habis")]
    Timeout,
    #[error("Kesalahan jaringan ke provider: {0}")]
    Network(String),
    #[error("Respons provider tidak dapat diproses: {0}")]
    InvalidResponse(String),
}

/// Unified trait implemented by every music catalog source in Pita.
pub trait MusicProvider: Send + Sync {
    /// Canonical provider identifier.
    fn id(&self) -> ProviderId;

    /// Returns `true` when this provider is configured and ready to serve queries.
    fn is_enabled(&self) -> bool;

    /// Searches tracks matching `query`, capped at `limit`.
    fn search<'a>(&'a self, query: &'a str, limit: usize) -> ProviderFuture<'a, Vec<TrackSummary>>;

    /// Fetches normalized track metadata for an external identifier, if available.
    fn get_metadata<'a>(&'a self, external_id: &'a str)
    -> ProviderFuture<'a, Option<TrackSummary>>;

    /// Resolves how the client should play the track (`AudioStream` or visible `YoutubeEmbed`).
    fn resolve_playback<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, PlaybackDescriptor>;
}

/// Normalizes a license URL to check whether an Internet Archive item clearly permits free streaming.
pub fn is_allowed_archive_license_url(raw_url: Option<&str>) -> bool {
    let Some(url) = raw_url.map(|s| s.trim().to_ascii_lowercase()) else {
        return false;
    };
    if !(url.starts_with("https://") || url.starts_with("http://")) {
        return false;
    }
    url.contains("creativecommons.org/publicdomain/")
        || url.contains("creativecommons.org/licenses/")
        || url.contains("publicdomain")
}

/// Formats a short human-readable license name from an Internet Archive `licenseurl`.
pub fn format_license_label_from_url(url: &str) -> String {
    let lower = url.to_ascii_lowercase();
    if lower.contains("publicdomain/zero/1.0") {
        "CC0 1.0".to_string()
    } else if lower.contains("publicdomain/mark") {
        "Public Domain".to_string()
    } else if lower.contains("/by-nc-nd/") {
        "CC BY-NC-ND".to_string()
    } else if lower.contains("/by-nc-sa/") {
        "CC BY-NC-SA".to_string()
    } else if lower.contains("/by-nc/") {
        "CC BY-NC".to_string()
    } else if lower.contains("/by-nd/") {
        "CC BY-ND".to_string()
    } else if lower.contains("/by-sa/") {
        "CC BY-SA".to_string()
    } else if lower.contains("/by/") {
        "CC BY".to_string()
    } else {
        "Creative Commons".to_string()
    }
}

/// Builds a shared `reqwest::Client` with a clear User-Agent and timeout.
pub fn build_http_client(timeout_secs: u64) -> reqwest::Client {
    reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(timeout_secs))
        .user_agent("PitaAudioStream/0.1 (+https://github.com/Enen1sm/Pita-Audio-Stream-Software)")
        .build()
        .unwrap_or_else(|_| reqwest::Client::new())
}
