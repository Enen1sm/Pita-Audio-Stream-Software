//! Synthetic CC0 1.0 audio seeder for safe local testing without external copyrighted files.

use std::f32::consts::TAU;
use std::path::Path;

use sqlx::SqlitePool;

use super::count_tracks;

struct DemoTrackSpec {
    id: &'static str,
    title: &'static str,
    artist_id: &'static str,
    album_id: &'static str,
    track_number: i64,
    duration_secs: u32,
    freqs_hz: [f32; 3],
    file_key: &'static str,
}

const DEMO_TRACKS: [DemoTrackSpec; 3] = [
    DemoTrackSpec {
        id: "demo-track-01",
        title: "Kaset Senja (Nada A)",
        artist_id: "demo-artist-01",
        album_id: "demo-album-01",
        track_number: 1,
        duration_secs: 7,
        freqs_hz: [220.0, 277.18, 329.63],
        file_key: "demo-01-senja.wav",
    },
    DemoTrackSpec {
        id: "demo-track-02",
        title: "Sinyal Pita 02",
        artist_id: "demo-artist-01",
        album_id: "demo-album-01",
        track_number: 2,
        duration_secs: 6,
        freqs_hz: [246.94, 293.66, 369.99],
        file_key: "demo-02-sinyal.wav",
    },
    DemoTrackSpec {
        id: "demo-track-03",
        title: "Arsip Gelombang Tenang",
        artist_id: "demo-artist-02",
        album_id: "demo-album-02",
        track_number: 1,
        duration_secs: 8,
        freqs_hz: [196.0, 246.94, 293.66],
        file_key: "demo-03-gelombang.wav",
    },
];

/// Generates valid 16-bit mono PCM WAV audio bytes with smooth fade-in/out.
pub fn generate_synthetic_wav(duration_secs: u32, freqs_hz: [f32; 3]) -> Vec<u8> {
    let sample_rate: u32 = 22_050;
    let num_samples = sample_rate * duration_secs;
    let data_bytes = num_samples * 2;
    let mut buf = Vec::with_capacity(44 + data_bytes as usize);

    // Standard RIFF/WAVE header (PCM 16-bit mono)
    buf.extend_from_slice(b"RIFF");
    buf.extend_from_slice(&(36 + data_bytes).to_le_bytes());
    buf.extend_from_slice(b"WAVEfmt ");
    buf.extend_from_slice(&16_u32.to_le_bytes());
    buf.extend_from_slice(&1_u16.to_le_bytes()); // PCM
    buf.extend_from_slice(&1_u16.to_le_bytes()); // Mono
    buf.extend_from_slice(&sample_rate.to_le_bytes());
    buf.extend_from_slice(&(sample_rate * 2).to_le_bytes());
    buf.extend_from_slice(&2_u16.to_le_bytes());
    buf.extend_from_slice(&16_u16.to_le_bytes());
    buf.extend_from_slice(b"data");
    buf.extend_from_slice(&data_bytes.to_le_bytes());

    let fade_samples = (sample_rate / 4) as f32;
    for i in 0..num_samples {
        let t = i as f32 / sample_rate as f32;
        let envelope_in = ((i as f32) / fade_samples).min(1.0);
        let envelope_out = (((num_samples - 1 - i) as f32) / fade_samples).min(1.0);
        let lfo = 0.78 + 0.22 * (TAU * 0.35 * t).sin();
        let chord = ((TAU * freqs_hz[0] * t).sin()
            + 0.65 * (TAU * freqs_hz[1] * t).sin()
            + 0.45 * (TAU * freqs_hz[2] * t).sin())
            / 2.1;
        let sample = (chord * envelope_in * envelope_out * lfo * 0.28 * i16::MAX as f32) as i16;
        buf.extend_from_slice(&sample.to_le_bytes());
    }

    buf
}

/// Seeds 3 synthetic CC0 1.0 audio tracks when the library is empty and `PITA_SEED_DEMO` is enabled.
pub async fn seed_demo_catalog_if_empty(
    pool: &SqlitePool,
    audio_dir: &Path,
) -> Result<bool, Box<dyn std::error::Error>> {
    if count_tracks(pool).await? > 0 {
        return Ok(false);
    }

    std::fs::create_dir_all(audio_dir)?;

    sqlx::query(
        r#"
        INSERT OR IGNORE INTO artists (id, name, slug, bio)
        VALUES
            ('demo-artist-01', 'Gelombang Pita', 'gelombang-pita', 'Koleksi nada uji sintetis CC0 1.0.'),
            ('demo-artist-02', 'Ruang Rekaman', 'ruang-rekaman', 'Instrumen harmonik bebas lisensi.')
        "#,
    )
    .execute(pool)
    .await?;

    sqlx::query(
        r#"
        INSERT OR IGNORE INTO albums (id, artist_id, title, release_year)
        VALUES
            ('demo-album-01', 'demo-artist-01', 'Kaset Uji Sisi A', 2026),
            ('demo-album-02', 'demo-artist-02', 'Catatan Frekuensi', 2026)
        "#,
    )
    .execute(pool)
    .await?;

    for spec in DEMO_TRACKS {
        let wav_bytes = generate_synthetic_wav(spec.duration_secs, spec.freqs_hz);
        let file_size = wav_bytes.len() as i64;
        let dest = audio_dir.join(spec.file_key);
        std::fs::write(&dest, wav_bytes)?;

        sqlx::query(
            r#"
            INSERT INTO tracks (
                id, title, artist_id, album_id, track_number, duration_ms,
                audio_path, mime_type, file_size_bytes,
                source_type, license_name, license_url, attribution_text
            )
            VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, 'audio/wav', ?8,
                    'creative_commons', 'CC0 1.0',
                    'https://creativecommons.org/publicdomain/zero/1.0/',
                    'Audio uji sintetis internal Pita (CC0 1.0 Domain Publik)')
            "#,
        )
        .bind(spec.id)
        .bind(spec.title)
        .bind(spec.artist_id)
        .bind(spec.album_id)
        .bind(spec.track_number)
        .bind(i64::from(spec.duration_secs) * 1000)
        .bind(spec.file_key)
        .bind(file_size)
        .execute(pool)
        .await?;
    }

    Ok(true)
}
