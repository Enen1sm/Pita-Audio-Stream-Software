//! Registry coordinating parallel multi-provider searches, SQLite caching, and deduplication.

use std::sync::Arc;

use pita_shared::model::{
    PlaybackDescriptor, ProviderId, ProviderStatus, TrackSourceLink, TrackSummary,
};
use sqlx::SqlitePool;
use tokio::task::JoinSet;

use super::audius::AudiusProvider;
use super::internet_archive::InternetArchiveProvider;
use super::jamendo::JamendoProvider;
use super::local::LocalProvider;
use super::youtube::YoutubeProvider;
use super::{MusicProvider, ProviderError, build_http_client};
use crate::config::AppConfig;

fn provider_priority(provider: ProviderId) -> u8 {
    match provider {
        ProviderId::Local => 0,
        ProviderId::Audius => 1,
        ProviderId::Jamendo => 2,
        ProviderId::InternetArchive => 3,
        ProviderId::Youtube => 4,
    }
}

fn cache_ttl_seconds(provider: ProviderId) -> i64 {
    match provider {
        ProviderId::Local => 0,
        ProviderId::Audius => 300,            // 5 minutes
        ProviderId::Jamendo => 1_800,         // 30 minutes
        ProviderId::InternetArchive => 3_600, // 1 hour
        ProviderId::Youtube => 86_400,        // 24 hours (protects 100 search.list/day quota)
    }
}

/// Normalizes a track title/artist key for duplicate detection without changing display text.
pub fn normalize_dedup_text(input: &str) -> String {
    let mut cleaned = input.trim().to_ascii_lowercase();
    for suffix in [
        "(official audio)",
        "[official audio]",
        "(official video)",
        "[official video]",
        "(official music video)",
        "[official music video]",
        "(lyric video)",
        "[lyric video]",
        "(lyrics)",
        "[lyrics]",
    ] {
        cleaned = cleaned.replace(suffix, " ");
    }
    cleaned
        .chars()
        .map(|c| if c.is_alphanumeric() { c } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn tracks_are_duplicates(a: &TrackSummary, b: &TrackSummary) -> bool {
    let title_a = normalize_dedup_text(&a.title);
    let title_b = normalize_dedup_text(&b.title);
    let artist_a = normalize_dedup_text(&a.artist_name);
    let artist_b = normalize_dedup_text(&b.artist_name);
    if title_a.is_empty() || title_a != title_b || artist_a != artist_b {
        return false;
    }
    if a.duration_ms > 0 && b.duration_ms > 0 {
        (a.duration_ms - b.duration_ms).abs() <= 5_000
    } else {
        true
    }
}

fn track_to_source_link(track: &TrackSummary) -> TrackSourceLink {
    TrackSourceLink {
        provider: track.provider,
        external_id: track
            .external_id
            .clone()
            .unwrap_or_else(|| track.id.clone()),
        origin_url: track
            .origin_url
            .clone()
            .unwrap_or_else(|| format!("/api/tracks/{}", track.id)),
        license_name: track.license.license_name.clone(),
        license_url: track.license.license_url.clone(),
        attribution_text: track.license.attribution_text.clone(),
        playback_kind: track.playback_kind,
        stream_url: track.stream_url.clone(),
    }
}

/// Merges duplicate tracks across providers while keeping EVERY source link and attribution.
pub fn deduplicate_tracks(mut tracks: Vec<TrackSummary>) -> Vec<TrackSummary> {
    tracks.sort_by_key(|t| provider_priority(t.provider));
    let mut merged: Vec<TrackSummary> = Vec::new();

    for candidate in tracks {
        let candidate_sources = if candidate.sources.is_empty() {
            vec![track_to_source_link(&candidate)]
        } else {
            candidate.sources.clone()
        };

        if let Some(existing) = merged
            .iter_mut()
            .find(|m| tracks_are_duplicates(m, &candidate))
        {
            if existing.sources.is_empty() {
                existing.sources.push(track_to_source_link(existing));
            }
            for src in candidate_sources {
                let already = existing
                    .sources
                    .iter()
                    .any(|s| s.provider == src.provider && s.external_id == src.external_id);
                if !already {
                    existing.sources.push(src);
                }
            }
            if existing.duration_ms == 0 && candidate.duration_ms > 0 {
                existing.duration_ms = candidate.duration_ms;
            }
            if existing.artwork_url.is_none() && candidate.artwork_url.is_some() {
                existing.artwork_url = candidate.artwork_url;
            }
        } else {
            let mut item = candidate;
            if item.sources.is_empty() {
                item.sources = candidate_sources;
            }
            merged.push(item);
        }
    }

    merged
}

async fn read_cached_search(pool: &SqlitePool, cache_key: &str) -> Option<Vec<TrackSummary>> {
    let row: Option<(String,)> = sqlx::query_as(
        r#"
        SELECT response_json
        FROM provider_search_cache
        WHERE cache_key = ?1
          AND expires_at > strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
        LIMIT 1
        "#,
    )
    .bind(cache_key)
    .fetch_optional(pool)
    .await
    .ok()?;
    let (json,) = row?;
    serde_json::from_str(&json).ok()
}

async fn write_cached_search(
    pool: &SqlitePool,
    cache_key: &str,
    provider: ProviderId,
    tracks: &[TrackSummary],
) {
    let ttl = cache_ttl_seconds(provider);
    if ttl <= 0 {
        return;
    }
    let Ok(json) = serde_json::to_string(tracks) else {
        return;
    };
    let modifier = format!("+{ttl} seconds");
    let _ = sqlx::query(
        r#"
        INSERT OR REPLACE INTO provider_search_cache (cache_key, provider, response_json, expires_at)
        VALUES (?1, ?2, ?3, strftime('%Y-%m-%dT%H:%M:%SZ', 'now', ?4))
        "#,
    )
    .bind(cache_key)
    .bind(provider.as_str())
    .bind(json)
    .bind(modifier)
    .execute(pool)
    .await;
}

/// Coordinates all configured music providers (local + online).
pub struct ProviderRegistry {
    providers: Vec<Arc<dyn MusicProvider>>,
    pool: SqlitePool,
}

impl ProviderRegistry {
    /// Builds the default registry from `AppConfig`.
    pub fn from_config(pool: SqlitePool, config: &AppConfig) -> Self {
        let client = build_http_client(5);
        let online = config.online_providers_enabled;
        let providers: Vec<Arc<dyn MusicProvider>> = vec![
            Arc::new(LocalProvider::new(pool.clone())),
            Arc::new(AudiusProvider::new(
                client.clone(),
                config.audius_api_key.clone(),
                online,
            )),
            Arc::new(JamendoProvider::new(
                client.clone(),
                config.jamendo_client_id.clone(),
                online,
            )),
            Arc::new(InternetArchiveProvider::new(client.clone(), online)),
            Arc::new(YoutubeProvider::new(
                client,
                config.youtube_api_key.clone(),
                online,
            )),
        ];
        Self { providers, pool }
    }

    /// Builds a registry from explicit providers (used in unit/mock integration tests).
    pub fn from_providers(pool: SqlitePool, providers: Vec<Arc<dyn MusicProvider>>) -> Self {
        Self { providers, pool }
    }

    /// Searches across selected providers in parallel with caching and deduplication.
    pub async fn search_all(
        &self,
        query: &str,
        selected_sources: Option<&[ProviderId]>,
        include_youtube: bool,
        limit_per_provider: usize,
    ) -> (Vec<TrackSummary>, Vec<ProviderStatus>) {
        let trimmed = query.trim();
        if trimmed.is_empty() {
            return (Vec::new(), Vec::new());
        }

        let norm_q = trimmed.to_ascii_lowercase();
        let mut join_set = JoinSet::new();
        let mut statuses: Vec<ProviderStatus> = Vec::new();

        for provider in &self.providers {
            let pid = provider.id();
            if let Some(filter) = selected_sources
                && !filter.contains(&pid)
            {
                continue;
            }
            if pid == ProviderId::Youtube && !include_youtube {
                statuses.push(ProviderStatus {
                    provider: pid,
                    enabled: provider.is_enabled(),
                    ok: true,
                    result_count: 0,
                    message: Some(if provider.is_enabled() {
                        "Tekan Cari/Enter untuk mencari di YouTube".to_string()
                    } else {
                        "API key YouTube belum dikonfigurasi".to_string()
                    }),
                });
                continue;
            }
            if !provider.is_enabled() {
                statuses.push(ProviderStatus {
                    provider: pid,
                    enabled: false,
                    ok: false,
                    result_count: 0,
                    message: Some(format!(
                        "{} belum dikonfigurasi atau nonaktif",
                        pid.display_label()
                    )),
                });
                continue;
            }

            let provider = Arc::clone(provider);
            let pool = self.pool.clone();
            let q = trimmed.to_string();
            let cache_key = format!("{}:{}:{limit_per_provider}", pid.as_str(), norm_q);

            join_set.spawn(async move {
                if cache_ttl_seconds(pid) > 0
                    && let Some(cached) = read_cached_search(&pool, &cache_key).await
                {
                    let count = cached.len();
                    return (
                        cached,
                        ProviderStatus {
                            provider: pid,
                            enabled: true,
                            ok: true,
                            result_count: count,
                            message: Some("cache".to_string()),
                        },
                    );
                }

                match provider.search(&q, limit_per_provider).await {
                    Ok(tracks) => {
                        write_cached_search(&pool, &cache_key, pid, &tracks).await;
                        let count = tracks.len();
                        (
                            tracks,
                            ProviderStatus {
                                provider: pid,
                                enabled: true,
                                ok: true,
                                result_count: count,
                                message: None,
                            },
                        )
                    }
                    Err(err) => {
                        let msg = match err {
                            ProviderError::Disabled => "Tidak aktif".to_string(),
                            ProviderError::RateLimited => "Batas kuota tercapai".to_string(),
                            ProviderError::Timeout => "Timeout menghubungi sumber".to_string(),
                            ProviderError::Network(e) => format!("Gangguan jaringan: {e}"),
                            ProviderError::InvalidResponse(e) => {
                                format!("Respons tidak valid: {e}")
                            }
                        };
                        (
                            Vec::new(),
                            ProviderStatus {
                                provider: pid,
                                enabled: true,
                                ok: false,
                                result_count: 0,
                                message: Some(msg),
                            },
                        )
                    }
                }
            });
        }

        let mut all_tracks = Vec::new();
        while let Some(res) = join_set.join_next().await {
            if let Ok((tracks, status)) = res {
                all_tracks.extend(tracks);
                statuses.push(status);
            }
        }

        statuses.sort_by_key(|s| provider_priority(s.provider));
        let deduped = deduplicate_tracks(all_tracks);
        (deduped, statuses)
    }

    /// Resolves playback descriptor for a given provider + external ID.
    pub async fn resolve_playback(
        &self,
        provider_id: ProviderId,
        external_id: &str,
    ) -> Result<PlaybackDescriptor, ProviderError> {
        let provider = self
            .providers
            .iter()
            .find(|p| p.id() == provider_id)
            .ok_or(ProviderError::Disabled)?;
        provider.resolve_playback(external_id).await
    }
}
