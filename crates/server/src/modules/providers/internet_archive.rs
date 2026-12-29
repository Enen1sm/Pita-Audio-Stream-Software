//! Internet Archive audio provider (`advancedsearch.php` + `/metadata/{id}`).
//! Strictly filters items with an explicit Creative Commons / Public Domain `licenseurl`.

use pita_shared::model::{
    LicenseAttribution, PlaybackDescriptor, PlaybackKind, ProviderId, SourceType, TrackSourceLink,
    TrackSummary,
};
use pita_shared::validation::encode_query_component;
use serde::Deserialize;

use super::{
    MusicProvider, ProviderError, ProviderFuture, format_license_label_from_url,
    is_allowed_archive_license_url,
};

#[derive(Debug, Deserialize)]
struct ArchiveSearchWrapper {
    response: ArchiveSearchBody,
}

#[derive(Debug, Deserialize)]
struct ArchiveSearchBody {
    #[serde(default)]
    docs: Vec<ArchiveDoc>,
}

#[derive(Debug, Deserialize)]
struct ArchiveDoc {
    identifier: String,
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    creator: Option<serde_json::Value>,
    #[serde(default)]
    licenseurl: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ArchiveMetadataResponse {
    #[serde(default)]
    files: Vec<ArchiveFile>,
    #[serde(default)]
    metadata: Option<ArchiveItemMetadata>,
}

#[derive(Debug, Deserialize)]
struct ArchiveItemMetadata {
    #[serde(default)]
    title: Option<String>,
    #[serde(default)]
    creator: Option<serde_json::Value>,
    #[serde(default)]
    licenseurl: Option<String>,
}

#[derive(Debug, Deserialize)]
struct ArchiveFile {
    name: String,
    #[serde(default)]
    format: Option<String>,
    #[serde(default)]
    length: Option<String>,
}

fn creator_to_string(val: Option<&serde_json::Value>) -> String {
    match val {
        Some(serde_json::Value::String(s)) if !s.trim().is_empty() => s.trim().to_string(),
        Some(serde_json::Value::Array(arr)) => arr
            .iter()
            .filter_map(|v| v.as_str())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .collect::<Vec<_>>()
            .join(", "),
        _ => "Internet Archive".to_string(),
    }
}

fn parse_archive_length_ms(raw: Option<&str>) -> i64 {
    let Some(s) = raw.map(str::trim) else {
        return 0;
    };
    if let Ok(secs) = s.parse::<f64>() {
        return (secs.max(0.0) * 1000.0).round() as i64;
    }
    let parts: Vec<&str> = s.split(':').collect();
    match parts.as_slice() {
        [mm, ss] => {
            let m = mm.parse::<i64>().unwrap_or(0);
            let sec = ss.parse::<f64>().unwrap_or(0.0);
            (m * 60_000) + (sec * 1000.0).round() as i64
        }
        [hh, mm, ss] => {
            let h = hh.parse::<i64>().unwrap_or(0);
            let m = mm.parse::<i64>().unwrap_or(0);
            let sec = ss.parse::<f64>().unwrap_or(0.0);
            (h * 3_600_000) + (m * 60_000) + (sec * 1000.0).round() as i64
        }
        _ => 0,
    }
}

fn pick_best_audio_file(files: &[ArchiveFile]) -> Option<(&ArchiveFile, &'static str)> {
    let is_mp3 = |f: &ArchiveFile| {
        let fmt = f.format.as_deref().unwrap_or("").to_ascii_lowercase();
        let name = f.name.to_ascii_lowercase();
        name.ends_with(".mp3") || fmt.contains("mp3")
    };
    let is_ogg = |f: &ArchiveFile| {
        let name = f.name.to_ascii_lowercase();
        name.ends_with(".ogg") || name.ends_with(".oga")
    };
    let is_flac = |f: &ArchiveFile| f.name.to_ascii_lowercase().ends_with(".flac");

    if let Some(f) = files.iter().find(|f| is_mp3(f)) {
        return Some((f, "audio/mpeg"));
    }
    if let Some(f) = files.iter().find(|f| is_ogg(f)) {
        return Some((f, "audio/ogg"));
    }
    if let Some(f) = files.iter().find(|f| is_flac(f)) {
        return Some((f, "audio/flac"));
    }
    None
}

pub struct InternetArchiveProvider {
    client: reqwest::Client,
    enabled: bool,
}

impl InternetArchiveProvider {
    pub fn new(client: reqwest::Client, enabled: bool) -> Self {
        Self { client, enabled }
    }

    fn canonical_download_url(identifier: &str, filename: &str) -> String {
        let encoded_name = filename
            .split('/')
            .map(encode_query_component)
            .collect::<Vec<_>>()
            .join("/");
        format!("https://archive.org/download/{identifier}/{encoded_name}")
    }
}

impl MusicProvider for InternetArchiveProvider {
    fn id(&self) -> ProviderId {
        ProviderId::InternetArchive
    }

    fn is_enabled(&self) -> bool {
        self.enabled
    }

    fn search<'a>(&'a self, query: &'a str, limit: usize) -> ProviderFuture<'a, Vec<TrackSummary>> {
        Box::pin(async move {
            if !self.enabled {
                return Err(ProviderError::Disabled);
            }
            let q_expr = format!(
                "mediatype:audio AND licenseurl:(*creativecommons.org*) AND ({})",
                query.trim()
            );
            let encoded = encode_query_component(&q_expr);
            let url = format!(
                "https://archive.org/advancedsearch.php?q={encoded}&fl[]=identifier&fl[]=title&fl[]=creator&fl[]=licenseurl&rows={}&output=json",
                limit.clamp(1, 12)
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
            let payload: ArchiveSearchWrapper = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;

            let mut tracks = Vec::new();
            for doc in payload.response.docs {
                if !is_allowed_archive_license_url(doc.licenseurl.as_deref()) {
                    continue;
                }
                let license_url = doc.licenseurl.unwrap_or_default();
                let license_name = format_license_label_from_url(&license_url);
                let artist_name = creator_to_string(doc.creator.as_ref());
                let title = doc
                    .title
                    .filter(|t| !t.trim().is_empty())
                    .unwrap_or_else(|| doc.identifier.clone());
                let origin_url = format!("https://archive.org/details/{}", doc.identifier);
                let attribution_text = format!("{artist_name} — Internet Archive ({license_name})");

                let source_link = TrackSourceLink {
                    provider: ProviderId::InternetArchive,
                    external_id: doc.identifier.clone(),
                    origin_url: origin_url.clone(),
                    license_name: license_name.clone(),
                    license_url: Some(license_url.clone()),
                    attribution_text: attribution_text.clone(),
                    playback_kind: PlaybackKind::AudioStream,
                    stream_url: None,
                };

                tracks.push(TrackSummary {
                    id: format!("internet_archive:{}", doc.identifier),
                    title,
                    artist_id: format!("archive-artist:{}", doc.identifier),
                    artist_name,
                    album_id: None,
                    album_title: None,
                    duration_ms: 0,
                    license: LicenseAttribution {
                        source_type: SourceType::CreativeCommons,
                        license_name,
                        license_url: Some(license_url),
                        attribution_text,
                    },
                    provider: ProviderId::InternetArchive,
                    external_id: Some(doc.identifier),
                    origin_url: Some(origin_url),
                    artwork_url: None,
                    playback_kind: PlaybackKind::AudioStream,
                    stream_url: None,
                    sources: vec![source_link],
                });
            }

            Ok(tracks)
        })
    }

    fn get_metadata<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, Option<TrackSummary>> {
        Box::pin(async move {
            let url = format!("https://archive.org/metadata/{external_id}");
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
            let payload: ArchiveMetadataResponse = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;

            let meta = payload.metadata;
            let license_url = meta.as_ref().and_then(|m| m.licenseurl.as_deref());
            if !is_allowed_archive_license_url(license_url) {
                return Ok(None);
            }
            let Some((audio_file, _mime)) = pick_best_audio_file(&payload.files) else {
                return Ok(None);
            };
            let stream_url = Self::canonical_download_url(external_id, &audio_file.name);
            let lic_url = license_url.unwrap_or_default().to_string();
            let lic_name = format_license_label_from_url(&lic_url);
            let artist_name = creator_to_string(meta.as_ref().and_then(|m| m.creator.as_ref()));
            let title = meta
                .and_then(|m| m.title)
                .filter(|t| !t.trim().is_empty())
                .unwrap_or_else(|| external_id.to_string());
            let origin_url = format!("https://archive.org/details/{external_id}");
            let attribution_text = format!("{artist_name} — Internet Archive ({lic_name})");

            let source_link = TrackSourceLink {
                provider: ProviderId::InternetArchive,
                external_id: external_id.to_string(),
                origin_url: origin_url.clone(),
                license_name: lic_name.clone(),
                license_url: Some(lic_url.clone()),
                attribution_text: attribution_text.clone(),
                playback_kind: PlaybackKind::AudioStream,
                stream_url: Some(stream_url.clone()),
            };

            Ok(Some(TrackSummary {
                id: format!("internet_archive:{external_id}"),
                title,
                artist_id: format!("archive-artist:{external_id}"),
                artist_name,
                album_id: None,
                album_title: None,
                duration_ms: parse_archive_length_ms(audio_file.length.as_deref()),
                license: LicenseAttribution {
                    source_type: SourceType::CreativeCommons,
                    license_name: lic_name,
                    license_url: Some(lic_url),
                    attribution_text,
                },
                provider: ProviderId::InternetArchive,
                external_id: Some(external_id.to_string()),
                origin_url: Some(origin_url),
                artwork_url: None,
                playback_kind: PlaybackKind::AudioStream,
                stream_url: Some(stream_url),
                sources: vec![source_link],
            }))
        })
    }

    fn resolve_playback<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, PlaybackDescriptor> {
        Box::pin(async move {
            let url = format!("https://archive.org/metadata/{external_id}");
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
            let payload: ArchiveMetadataResponse = resp
                .json()
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;
            let license_url = payload
                .metadata
                .as_ref()
                .and_then(|m| m.licenseurl.as_deref());
            if !is_allowed_archive_license_url(license_url) {
                return Err(ProviderError::InvalidResponse(
                    "Item Internet Archive ini tidak memiliki lisensi terbuka yang jelas".into(),
                ));
            }
            let (audio_file, mime) = pick_best_audio_file(&payload.files).ok_or_else(|| {
                ProviderError::InvalidResponse("File audio yang didukung tidak ditemukan".into())
            })?;
            Ok(PlaybackDescriptor::AudioStream {
                url: Self::canonical_download_url(external_id, &audio_file.name),
                mime_type: Some(mime.to_string()),
            })
        })
    }
}
