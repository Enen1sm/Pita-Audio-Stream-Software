-- Phase 4+ Online Streaming Multi-Source Migration
-- Additive migration extending `tracks` safely so playlists, favorites, and play_history
-- can seamlessly hold tracks from Local uploads, Audius, Jamendo, Internet Archive, and YouTube.

PRAGMA foreign_keys = OFF;

CREATE TABLE tracks_new (
    id TEXT PRIMARY KEY NOT NULL,
    title TEXT NOT NULL,
    artist_id TEXT NOT NULL REFERENCES artists(id) ON DELETE CASCADE,
    album_id TEXT REFERENCES albums(id) ON DELETE SET NULL,
    uploader_id TEXT REFERENCES users(id) ON DELETE SET NULL,
    track_number INTEGER,
    duration_ms INTEGER NOT NULL DEFAULT 0,
    audio_path TEXT NOT NULL,
    mime_type TEXT NOT NULL,
    file_size_bytes INTEGER NOT NULL DEFAULT 0,
    source_type TEXT NOT NULL CHECK (
        source_type IN ('user_upload', 'creative_commons', 'external_stream', 'youtube_embed')
    ),
    license_name TEXT NOT NULL,
    license_url TEXT,
    attribution_text TEXT NOT NULL,
    provider TEXT NOT NULL DEFAULT 'local',
    external_id TEXT,
    origin_url TEXT,
    artwork_url TEXT,
    playback_kind TEXT NOT NULL DEFAULT 'audio_stream' CHECK (
        playback_kind IN ('audio_stream', 'youtube_embed')
    ),
    external_stream_url TEXT,
    created_at TEXT NOT NULL DEFAULT (strftime('%Y-%m-%dT%H:%M:%SZ', 'now'))
);

INSERT INTO tracks_new (
    id, title, artist_id, album_id, uploader_id, track_number, duration_ms,
    audio_path, mime_type, file_size_bytes, source_type, license_name,
    license_url, attribution_text, provider, external_id, origin_url,
    artwork_url, playback_kind, external_stream_url, created_at
)
SELECT
    id, title, artist_id, album_id, uploader_id, track_number, duration_ms,
    audio_path, mime_type, file_size_bytes, source_type, license_name,
    license_url, attribution_text, 'local', NULL, NULL,
    NULL, 'audio_stream', NULL, created_at
FROM tracks;

DROP TABLE tracks;
ALTER TABLE tracks_new RENAME TO tracks;

CREATE INDEX IF NOT EXISTS idx_tracks_artist_id ON tracks(artist_id);
CREATE INDEX IF NOT EXISTS idx_tracks_album_id ON tracks(album_id);
CREATE INDEX IF NOT EXISTS idx_tracks_title ON tracks(title);
CREATE UNIQUE INDEX IF NOT EXISTS idx_tracks_provider_external
    ON tracks(provider, external_id)
    WHERE external_id IS NOT NULL;

CREATE TABLE IF NOT EXISTS track_sources (
    id TEXT PRIMARY KEY NOT NULL,
    track_id TEXT NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
    provider TEXT NOT NULL,
    external_id TEXT NOT NULL,
    origin_url TEXT NOT NULL,
    license_name TEXT NOT NULL,
    license_url TEXT,
    attribution_text TEXT NOT NULL,
    UNIQUE(track_id, provider, external_id)
);

CREATE INDEX IF NOT EXISTS idx_track_sources_track_id ON track_sources(track_id);

CREATE TABLE IF NOT EXISTS provider_search_cache (
    cache_key TEXT PRIMARY KEY NOT NULL,
    provider TEXT NOT NULL,
    response_json TEXT NOT NULL,
    expires_at TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_provider_search_cache_expires
    ON provider_search_cache(expires_at);

PRAGMA foreign_keys = ON;
