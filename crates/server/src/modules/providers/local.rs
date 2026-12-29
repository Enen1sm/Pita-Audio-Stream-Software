//! Local SQLite catalog provider wrapping existing Phase 1–4 library/player storage.

use pita_shared::model::{PlaybackDescriptor, ProviderId, TrackSummary};
use sqlx::SqlitePool;

use super::{MusicProvider, ProviderError, ProviderFuture};
use crate::modules::{library, player};

pub struct LocalProvider {
    pool: SqlitePool,
}

impl LocalProvider {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }
}

impl MusicProvider for LocalProvider {
    fn id(&self) -> ProviderId {
        ProviderId::Local
    }

    fn is_enabled(&self) -> bool {
        true
    }

    fn search<'a>(&'a self, query: &'a str, limit: usize) -> ProviderFuture<'a, Vec<TrackSummary>> {
        Box::pin(async move {
            let mut res = library::search_catalog(&self.pool, query, None)
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;
            res.tracks.truncate(limit);
            Ok(res.tracks)
        })
    }

    fn get_metadata<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, Option<TrackSummary>> {
        Box::pin(async move {
            let detail = player::fetch_track_detail(&self.pool, external_id)
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?;
            Ok(detail.map(|d| d.track))
        })
    }

    fn resolve_playback<'a>(
        &'a self,
        external_id: &'a str,
    ) -> ProviderFuture<'a, PlaybackDescriptor> {
        Box::pin(async move {
            let detail = player::fetch_track_detail(&self.pool, external_id)
                .await
                .map_err(|err| ProviderError::InvalidResponse(err.to_string()))?
                .ok_or_else(|| {
                    ProviderError::InvalidResponse("Lagu lokal tidak ditemukan".into())
                })?;
            Ok(PlaybackDescriptor::AudioStream {
                url: detail.stream_url,
                mime_type: None,
            })
        })
    }
}
