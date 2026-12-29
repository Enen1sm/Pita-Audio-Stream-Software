//! YouTube Data API v3 search provider paired with official visible IFrame playback.
//! `search.list` costs 100 quota units (default ~100 calls/day), so searches are only triggered
//! explicitly with SQLite caching (24h TTL). No audio-only extraction or hidden players.

use std::collections::HashMap;

use pita_shared::model::{
    LicenseAttribution, PlaybackDescriptor, PlaybackKind, ProviderId, SourceType, TrackSourceLink,
    TrackSummary,
};
use pita_shared::validation::encode_query_component;
use serde::Deserialize;

use super::{MusicProvider, ProviderError, ProviderFuture};

const YT_API_BASE: &str = "https://www.googleapis.com/youtube/v3";

#[derive(Debug, Deserialize)]
struct YtSearchResponse {
    #[serde(default)]
    items: Vec<YtSearchItem>,
}

#[derive(Debug, Deserialize)]
struct YtSearchItem {
    id: YtVideoId,
    snippet: YtSnippet,
}

#[derive(Debug, Deserialize)]
struct YtVideoId {
    #[serde(rename = "videoId")]
    video_id: Option<String>,
}

#[derive(Debug, Deserialize)]
struct YtSnippet {
    title: String,
    #[serde(rename = "channelId", default)]
    channel_id: String,
    #[serde(rename = "channelTitle", default)]
    channel_title: String,
    #[serde(default)]
    thumbnails: Option<YtThumbnails>,
}

#[derive(Debug, Deserialize)]
struct YtThumbnails {
    medium: Option<YtThumb>,
    default: Option<YtThumb>,
}

#[derive(Debug, Deserialize)]
struct YtThumb {
    url: String,
}

#[derive(Debug, Deserialize)]
struct YtVideosResponse {
    #[serde(default)]
    items: Vec<YtVideoDetail>,
}

#[derive(Debug, Deserialize)]
struct YtVideoDetail {
    id: String,
    #[serde(rename = "contentDetails")]
    content_details: Option<YtContentDetails>,
    snippet: Option<YtSnippet>,
}

#[derive(Debug, Deserialize)]
struct YtContentDetails {
    duration: Option<String>,
}

/// Parses an ISO-8601 duration string (e.g. `PT3M42S`, `PT1H2M5S`) into milliseconds.
pub fn parse_iso8601_duration_ms(raw: &str) -> i64 {
    let Some(rest) = raw.strip_prefix("PT") else {
        return 0;
    };
    let mut total_secs: i64 = 0;
    let mut num = String::new();
    for ch in rest.chars() {
        if ch.is_ascii_digit() {
            num.push(ch);
        } else {
            let val = num.parse::<i64>().unwrap_or(0);
            num.clear();
            match ch {
                'H' => total_secs += val * 3600,
                'M' => total_secs += val * 60,
                'S' => total_secs += val,
                _ => {}
            }
        }
    }
    total_secs * 1000
}

pub struct YoutubeProvider {
    client: reqwest::Client,
    api_key: Option<String>,
    enabled: bool,
}

impl YoutubeProvider {
    pub fn new(client: reqwest::Client, api_key: Option<String>, enabled: bool) -> Self {
        let active = enabled && api_key.as_deref().is_some_and(|s| !s.is_empty());
        Self {
            client,
            api_key,
            enabled: active,
        }
    }

    fn map_track(video_id: String, snippet: YtSnippet, duration_ms: i64) -> TrackSummary {
        let watch_url = format!("https://www.youtube.com/watch?v={video_id}");
        let artwork_url = snippet
            .thumbnails
            .and_then(|t| t.medium.or(t.default))
            .map(|t| t.url);
        let license_name = "YouTube IFrame".to_string();
        let license_url = Some("https://www.youtube.com/t/terms".to_string());
        let attribution_text = format!("{} — YouTube", snippet.channel_title);

        let source_link = TrackSourceLink {
            provider: ProviderId::Youtube,
            external_id: video_id.clone(),
            origin_url: watch_url.clone(),
            license_name: license_name.clone(),
            license_url: license_url.clone(),
            attribution_text: attribution_text.clone(),
            playback_kind: PlaybackKind::YoutubeEmbed,
            stream_url: None,
        };

        TrackSummary {
            id: format!("youtube:{video_id}"),
            title: snippet.title,
            artist_id: format!("youtube-channel:{}", snippet.channel_id),
            artist_name: snippet.channel_title,
            album_id: None,
            album_title: None,
            duration_ms,
            license: LicenseAttribution {
                source_type: SourceType::YoutubeEmbed,
                license_name,
                license_url,
                attribution_text,
            },
            provider: ProviderId::Youtube,
            external_id: Some(video_id),
            origin_url: Some(watch_url),
            artwork_url,
            playback_kind: PlaybackKind::YoutubeEmbed,
            stream_url: None,
            sources: vec![source_link],
        }
    }
}

impl MusicProvider for YoutubeProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Youtube
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn search<'a>(&'a self, query: &'a str, limit: usize) -> ProviderFuture<'a, Vec<TrackSummary>> {
        Box::pin(async move {
            let Some(api_key) = &self.api_key else {
                return Err(ProviderError::Disabled);
            };
            if !self.enabled {
                return Err(ProviderError::Disabled);
            }
            let encoded = encode_query_component(query.trim());
            let search_url = format!(
                "{YT_API_BASE}/search?part=snippet&type=video&videoEmbeddable=true&videoCategoryId=10&maxResults={}&q={encoded}&key={}",
                limit.clamp(1, 10),
                encode_query_component(api_key)
            );

            let resp = self.client.get(&search_url).send().await.map_err(|err| {
                if err.is_timeout() {
                    ProviderError::Timeout
                } else {
                    ProviderError::Network(err.to_string())
                }
            })?;
            if resp.status() == reqwest::StatusCode::TOO_MANY_REQUESTS
                || resp.status() == reqwest::StatusCode::FORBIDDEN
            {
                return Err(ProviderError::RateLimited);
            }
            if !resp.status().is_success() {
                return Err(ProviderError::InvalidResponse(format!(
                    "HTTP {}",
                    resp.status()
                )));
            }

            let payload: YtSearchResponse = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;

            let ids: Vec<String> = payload
                .items
                .iter()
                .filter_map(|item| item.id.video_id.clone())
                .collect();

            let mut durations: HashMap<String, i64> = HashMap::new();
            if !ids.is_empty() {
                let ids_param = ids.join(",");
                let videos_url = format!(
                    "{YT_API_BASE}/videos?part=contentDetails&id={}&key={}",
                    encode_query_component(&ids_param),
                    encode_query_component(api_key)
                );
                if let Ok(v_resp) = self.client.get(&videos_url).send().await
                    && v_resp.status().is_success()
                    && let Ok(v_json) = v_resp.json::<YtVideosResponse>().await
                {
                    for v in v_json.items {
                        if let Some(iso) = v.content_details.and_then(|c| c.duration) {
                            durations.insert(v.id, parse_iso8601_duration_ms(&iso));
                        }
                    }
                }
            }

            Ok(payload
                .items
                .into_iter()
                .filter_map(|item| {
                    let vid = item.id.video_id?;
                    let dur = durations.get(&vid).copied().unwrap_or(0);
                    Some(Self::map_track(vid, item.snippet, dur))
                })
                .collect())
        })
    }

    fn get_metadata<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, Option<TrackSummary>> {
        Box::pin(async move {
            let Some(api_key) = &self.api_key else {
                return Err(ProviderError::Disabled);
            };
            let url = format!(
                "{YT_API_BASE}/videos?part=snippet,contentDetails&id={}&key={}",
                encode_query_component(external_id),
                encode_query_component(api_key)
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
            let payload: YtVideosResponse = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;
            let Some(item) = payload.items.into_iter().next() else {
                return Ok(None);
            };
            let Some(snippet) = item.snippet else {
                return Ok(None);
            };
            let dur = item
                .content_details
                .and_then(|c| c.duration)
                .map(|iso| parse_iso8601_duration_ms(&iso))
                .unwrap_or(0);
            Ok(Some(Self::map_track(item.id, snippet, dur)))
        })
    }

    fn resolve_playback<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, PlaybackDescriptor> {
        Box::pin(async move {
            Ok(PlaybackDescriptor::YoutubeEmbed {
                video_id: external_id.to_string(),
                watch_url: format!("https://www.youtube.com/watch?v={external_id}"),
            })
        })
    }
}
