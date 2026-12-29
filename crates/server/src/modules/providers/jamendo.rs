//! Jamendo API v3.0 provider (Creative Commons catalog).
//! Requires `PITA_JAMENDO_CLIENT_ID`; non-commercial free tier cap is 35,000 requests/month.

use pita_shared::model::{
    LicenseAttribution, PlaybackDescriptor, PlaybackKind, ProviderId, SourceType, TrackSourceLink,
    TrackSummary,
};
use pita_shared::validation::encode_query_component;
use serde::Deserialize;

use super::{MusicProvider, ProviderError, ProviderFuture, format_license_label_from_url};

const JAMENDO_BASE_URL: &str = "https://api.jamendo.com/v3.0";

#[derive(Debug, Deserialize)]
struct JamendoResponse {
    #[serde(default)]
    results: Vec<JamendoTrack>,
}

#[derive(Debug, Deserialize)]
struct JamendoTrack {
    id: String,
    name: String,
    #[serde(default)]
    duration: i64,
    #[serde(default)]
    artist_id: String,
    #[serde(default)]
    artist_name: String,
    #[serde(default)]
    album_name: Option<String>,
    #[serde(default)]
    album_image: Option<String>,
    #[serde(default)]
    audio: String,
    #[serde(default)]
    shareurl: Option<String>,
    #[serde(default)]
    license_ccurl: Option<String>,
}

pub struct JamendoProvider {
    client: reqwest::Client,
    client_id: Option<String>,
    enabled: bool,
}

impl JamendoProvider {
    pub fn new(client: reqwest::Client, client_id: Option<String>, enabled: bool) -> Self {
        let active = enabled && client_id.as_deref().is_some_and(|s| !s.is_empty());
        Self {
            client,
            client_id,
            enabled: active,
        }
    }

    fn map_track(raw: JamendoTrack) -> Option<TrackSummary> {
        if raw.audio.trim().is_empty() {
            return None;
        }
        let license_url = raw
            .license_ccurl
            .filter(|u| u.starts_with("http://") || u.starts_with("https://"));
        let license_name = license_url
            .as_deref()
            .map(format_license_label_from_url)
            .unwrap_or_else(|| "Creative Commons".to_string());
        let origin_url = raw
            .shareurl
            .filter(|u| !u.trim().is_empty())
            .unwrap_or_else(|| format!("https://www.jamendo.com/track/{}", raw.id));
        let attribution_text = format!("{} — Jamendo ({license_name})", raw.artist_name);

        let source_link = TrackSourceLink {
            provider: ProviderId::Jamendo,
            external_id: raw.id.clone(),
            origin_url: origin_url.clone(),
            license_name: license_name.clone(),
            license_url: license_url.clone(),
            attribution_text: attribution_text.clone(),
            playback_kind: PlaybackKind::AudioStream,
            stream_url: Some(raw.audio.clone()),
        };

        Some(TrackSummary {
            id: format!("jamendo:{}", raw.id),
            title: raw.name,
            artist_id: format!("jamendo-artist:{}", raw.artist_id),
            artist_name: raw.artist_name,
            album_id: None,
            album_title: raw.album_name.filter(|s| !s.trim().is_empty()),
            duration_ms: raw.duration.max(0) * 1000,
            license: LicenseAttribution {
                source_type: SourceType::CreativeCommons,
                license_name,
                license_url,
                attribution_text,
            },
            provider: ProviderId::Jamendo,
            external_id: Some(raw.id),
            origin_url: Some(origin_url),
            artwork_url: raw.album_image.filter(|s| !s.trim().is_empty()),
            playback_kind: PlaybackKind::AudioStream,
            stream_url: Some(raw.audio),
            sources: vec![source_link],
        })
    }
}

impl MusicProvider for JamendoProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Jamendo
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn search<'a>(&'a self, query: &'a str, limit: usize) -> ProviderFuture<'a, Vec<TrackSummary>> {
        Box::pin(async move {
            let Some(client_id) = &self.client_id else {
                return Err(ProviderError::Disabled);
            };
            if !self.enabled {
                return Err(ProviderError::Disabled);
            }
            let encoded = encode_query_component(query.trim());
            let url = format!(
                "{JAMENDO_BASE_URL}/tracks/?client_id={}&format=json&limit={}&search={encoded}&include=licenses&audioformat=mp32",
                encode_query_component(client_id),
                limit.clamp(1, 20)
            );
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
            let payload: JamendoResponse = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;
            Ok(payload
                .results
                .into_iter()
                .filter_map(Self::map_track)
                .collect())
        })
    }

    fn get_metadata<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, Option<TrackSummary>> {
        Box::pin(async move {
            let Some(client_id) = &self.client_id else {
                return Err(ProviderError::Disabled);
            };
            let url = format!(
                "{JAMENDO_BASE_URL}/tracks/?client_id={}&format=json&id={}&include=licenses&audioformat=mp32",
                encode_query_component(client_id),
                encode_query_component(external_id)
            );
            let resp = self
                .client
                .get(&url)
                .send()
                .await
                .map_err(|err| ProviderError::Network(err.to_string()))?;
            if !resp.status().is_success() {
                return Err(ProviderError::InvalidResponse(format!(
                    "HTTP {}",
                    resp.status()
                )));
            }
            let payload: JamendoResponse = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;
            Ok(payload.results.into_iter().find_map(Self::map_track))
        })
    }

    fn resolve_playback<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, PlaybackDescriptor> {
        Box::pin(async move {
            let track = self.get_metadata(external_id).await?.ok_or_else(|| {
                ProviderError::InvalidResponse("Lagu Jamendo tidak ditemukan".into())
            })?;
            let url = track.stream_url.ok_or_else(|| {
                ProviderError::InvalidResponse("URL stream Jamendo kosong".into())
            })?;
            Ok(PlaybackDescriptor::AudioStream {
                url,
                mime_type: Some("audio/mpeg".to_string()),
            })
        })
    }
}
