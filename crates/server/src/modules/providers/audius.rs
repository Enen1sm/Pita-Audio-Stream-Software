//! Audius API v1 provider (`https://api.audius.co/v1`).
//! Respects Open Music License / artist opt-out flags and rate limits (10 req/s, 500k/mo free tier).

use pita_shared::model::{
    LicenseAttribution, PlaybackDescriptor, PlaybackKind, ProviderId, SourceType, TrackSourceLink,
    TrackSummary,
};
use pita_shared::validation::encode_query_component;
use serde::Deserialize;

use super::{MusicProvider, ProviderError, ProviderFuture};

const AUDIUS_BASE_URL: &str = "https://api.audius.co/v1";
const APP_NAME: &str = "pita_audio_stream";

#[derive(Debug, Deserialize)]
struct AudiusListResponse {
    #[serde(default)]
    data: Vec<AudiusTrack>,
}

#[derive(Debug, Deserialize)]
struct AudiusSingleResponse {
    data: Option<AudiusTrack>,
}

#[derive(Debug, Deserialize)]
struct AudiusUser {
    #[serde(default)]
    id: String,
    #[serde(default)]
    name: String,
    #[serde(default)]
    handle: String,
}

#[derive(Debug, Deserialize)]
struct AudiusArtwork {
    #[serde(rename = "480x480")]
    medium: Option<String>,
    #[serde(rename = "150x150")]
    small: Option<String>,
}

#[derive(Debug, Deserialize)]
struct AudiusTrack {
    id: String,
    title: String,
    #[serde(default)]
    duration: i64,
    #[serde(default)]
    permalink: Option<String>,
    #[serde(default)]
    is_streamable: Option<bool>,
    #[serde(default)]
    is_unlisted: Option<bool>,
    artwork: Option<AudiusArtwork>,
    user: Option<AudiusUser>,
}

pub struct AudiusProvider {
    client: reqwest::Client,
    api_key: Option<String>,
    enabled: bool,
}

impl AudiusProvider {
    pub fn new(client: reqwest::Client, api_key: Option<String>, enabled: bool) -> Self {
        Self {
            client,
            api_key,
            enabled,
        }
    }

    fn build_stream_url(&self, track_id: &str) -> String {
        let mut url = format!("{AUDIUS_BASE_URL}/tracks/{track_id}/stream?app_name={APP_NAME}");
        if let Some(key) = &self.api_key {
            url.push_str("&api_key=");
            url.push_str(&encode_query_component(key));
        }
        url
    }

    fn map_track(&self, raw: AudiusTrack) -> Option<TrackSummary> {
        if raw.is_streamable == Some(false) || raw.is_unlisted == Some(true) {
            return None;
        }
        let user = raw.user?;
        let artist_name = if user.name.trim().is_empty() {
            user.handle.clone()
        } else {
            user.name.clone()
        };
        let origin_url = raw
            .permalink
            .filter(|p| !p.trim().is_empty())
            .map(|p| {
                if p.starts_with("http://") || p.starts_with("https://") {
                    p
                } else {
                    format!("https://audius.co{p}")
                }
            })
            .unwrap_or_else(|| format!("https://audius.co/tracks/{}", raw.id));
        let artwork_url = raw.artwork.and_then(|a| a.medium.or(a.small));
        let stream_url = self.build_stream_url(&raw.id);
        let license_name = "Open Music License".to_string();
        let attribution_text = format!("{artist_name} — Audius");

        let source_link = TrackSourceLink {
            provider: ProviderId::Audius,
            external_id: raw.id.clone(),
            origin_url: origin_url.clone(),
            license_name: license_name.clone(),
            license_url: Some("https://audius.co/legal/terms-of-use".to_string()),
            attribution_text: attribution_text.clone(),
            playback_kind: PlaybackKind::AudioStream,
            stream_url: Some(stream_url.clone()),
        };

        Some(TrackSummary {
            id: format!("audius:{}", raw.id),
            title: raw.title,
            artist_id: format!("audius-artist:{}", user.id),
            artist_name,
            album_id: None,
            album_title: None,
            duration_ms: raw.duration.max(0) * 1000,
            license: LicenseAttribution {
                source_type: SourceType::ExternalStream,
                license_name,
                license_url: Some("https://audius.co/legal/terms-of-use".to_string()),
                attribution_text,
            },
            provider: ProviderId::Audius,
            external_id: Some(raw.id),
            origin_url: Some(origin_url),
            artwork_url,
            playback_kind: PlaybackKind::AudioStream,
            stream_url: Some(stream_url),
            sources: vec![source_link],
        })
    }
}

impl MusicProvider for AudiusProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Audius
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn search<'a>(&'a self, query: &'a str, limit: usize) -> ProviderFuture<'a, Vec<TrackSummary>> {
        Box::pin(async move {
            if !self.enabled {
                return Err(ProviderError::Disabled);
            }
            let encoded = encode_query_component(query.trim());
            let mut url = format!(
                "{AUDIUS_BASE_URL}/tracks/search?query={encoded}&limit={}&app_name={APP_NAME}",
                limit.clamp(1, 20)
            );
            if let Some(key) = &self.api_key {
                url.push_str("&api_key=");
                url.push_str(&encode_query_component(key));
            }

            let resp = self.client.get(&url).send().await.map_err(|err| {
                if err.is_timeout() {
                    ProviderError::Timeout
                } else {
                    ProviderError::Network(err.to_string())
                }
            })?;

            if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS {
                return Err(ProviderError::RateLimited);
            }
            if !resp.status().is_success() {
                return Err(ProviderError::InvalidResponse(format!(
                    "HTTP {}",
                    resp.status()
                )));
            }

            let payload: AudiusListResponse = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;

            Ok(payload
                .data
                .into_iter()
                .filter_map(|t| self.map_track(t))
                .collect())
        })
    }

    fn get_metadata<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, Option<TrackSummary>> {
        Box::pin(async move {
            if !self.enabled {
                return Err(ProviderError::Disabled);
            }
            let mut url = format!("{AUDIUS_BASE_URL}/tracks/{external_id}?app_name={APP_NAME}");
            if let Some(key) = &self.api_key {
                url.push_str("&api_key=");
                url.push_str(&encode_query_component(key));
            }
            let resp = self
                .client
                .get(&url)
                .send()
                .await
                .map_err(|err| ProviderError::Network(err.to_string()))?;
            if resp.status() == reqwest::StatusCode::NOT_FOUND {
                return Ok(None);
            }
            if !resp.status().is_success() {
                return Err(ProviderError::InvalidResponse(format!(
                    "HTTP {}",
                    resp.status()
                )));
            }
            let payload: AudiusSingleResponse = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;
            Ok(payload.data.and_then(|t| self.map_track(t)))
        })
    }

    fn resolve_playback<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, PlaybackDescriptor> {
        Box::pin(async move {
            Ok(PlaybackDescriptor::AudioStream {
                url: self.build_stream_url(external_id),
                mime_type: Some("audio/mpeg".to_string()),
            })
        })
    }
}
