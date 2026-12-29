//! Multipart audio upload handling with format verification, duration extraction,
//! safe disk storage, and mandatory license/ownership attribution.

use std::path::Path;

use axum::extract::Multipart;
use lofty::file::{AudioFile, FileType};
use lofty::probe::Probe;
use pita_shared::model::{
    LicenseAttribution, PlaybackKind, ProviderId, SourceType, TrackSummary, UploadTrackResponse,
};
use pita_shared::validation::{
    validate_album_title, validate_artist_name, validate_license_attribution, validate_track_title,
};
use sqlx::{Sqlite, SqlitePool, Transaction};
use tokio::io::AsyncWriteExt;
use uuid::Uuid;

use crate::config::AppConfig;
use crate::error::AppError;
use crate::modules::storage;

struct ProbedAudio {
    extension: &'static str,
    mime_type: &'static str,
    duration_ms: i64,
}

#[derive(Default)]
struct ParsedUploadFields {
    title: String,
    artist_name: String,
    album_title: Option<String>,
    release_year: Option<i64>,
    source_type: String,
    license_name: String,
    license_url: Option<String>,
    attribution_text: String,
    uploaded_path: Option<std::path::PathBuf>,
    uploaded_relative_key: Option<String>,
    uploaded_ext_hint: Option<String>,
    file_size_bytes: u64,
}

fn normalize_audio_ext(filename: Option<&str>, content_type: Option<&str>) -> Option<&'static str> {
    if let Some(name) = filename
        && let Some((_, ext)) = name.rsplit_once('.')
    {
        match ext.to_ascii_lowercase().as_str() {
            "wav" | "wave" => return Some("wav"),
            "mp3" => return Some("mp3"),
            "ogg" => return Some("ogg"),
            "oga" => return Some("oga"),
            "opus" => return Some("opus"),
            "flac" => return Some("flac"),
            "m4a" | "mp4" => return Some("m4a"),
            "aac" => return Some("aac"),
            _ => {}
        }
    }

    match content_type
        .map(|s| {
            s.split(';')
                .next()
                .unwrap_or("")
                .trim()
                .to_ascii_lowercase()
        })
        .as_deref()
    {
        Some("audio/wav" | "audio/x-wav" | "audio/wave") => Some("wav"),
        Some("audio/mpeg" | "audio/mp3") => Some("mp3"),
        Some("audio/ogg" | "application/ogg") => Some("ogg"),
        Some("audio/opus") => Some("opus"),
        Some("audio/flac" | "audio/x-flac") => Some("flac"),
        Some("audio/mp4" | "audio/x-m4a") => Some("m4a"),
        Some("audio/aac") => Some("aac"),
        _ => None,
    }
}

fn map_lofty_filetype(
    file_type: FileType,
    ext_hint: Option<&str>,
) -> Option<(&'static str, &'static str)> {
    match file_type {
        FileType::Wav => Some(("wav", "audio/wav")),
        FileType::Mpeg => Some(("mp3", "audio/mpeg")),
        FileType::Flac => Some(("flac", "audio/flac")),
        FileType::Vorbis => Some((
            if ext_hint == Some("oga") {
                "oga"
            } else {
                "ogg"
            },
            "audio/ogg",
        )),
        FileType::Opus => Some((
            if ext_hint == Some("ogg") {
                "ogg"
            } else {
                "opus"
            },
            "audio/ogg",
        )),
        FileType::Mp4 => Some(("m4a", "audio/mp4")),
        FileType::Aac => Some(("aac", "audio/aac")),
        _ => None,
    }
}

async fn probe_audio_file(path: &Path, ext_hint: Option<String>) -> Result<ProbedAudio, AppError> {
    let owned_path = path.to_path_buf();
    tokio::task::spawn_blocking(move || {
        let probe = Probe::open(&owned_path)
            .map_err(|_| AppError::BadRequest("File audio tidak dapat dibaca".to_string()))?
            .guess_file_type()
            .map_err(|_| AppError::BadRequest("Format file audio tidak dikenali".to_string()))?;

        let file_type = probe.file_type().ok_or_else(|| {
            AppError::BadRequest(
                "Format audio tidak didukung (dukung: MP3, WAV, OGG, Opus, FLAC, M4A, AAC)"
                    .to_string(),
            )
        })?;

        let (extension, mime_type) = map_lofty_filetype(file_type, ext_hint.as_deref())
            .ok_or_else(|| {
                AppError::BadRequest(
                    "Format audio tidak didukung (dukung: MP3, WAV, OGG, Opus, FLAC, M4A, AAC)"
                        .to_string(),
                )
            })?;

        let tagged = probe.read().map_err(|_| {
            AppError::BadRequest("Header audio rusak atau tidak dapat diproses".to_string())
        })?;

        let duration_ms = tagged.properties().duration().as_millis() as i64;
        if duration_ms <= 0 {
            return Err(AppError::BadRequest(
                "Durasi audio tidak valid atau file kosong".to_string(),
            ));
        }

        Ok(ProbedAudio {
            extension,
            mime_type,
            duration_ms,
        })
    })
    .await
    .map_err(|err| AppError::Internal(format!("Gagal menganalisis file audio: {err}")))?
}

fn slugify_name(input: &str) -> String {
    let mut slug = String::with_capacity(input.len());
    let mut prev_dash = false;
    for ch in input.trim().chars() {
        let lower = ch.to_ascii_lowercase();
        if lower.is_ascii_alphanumeric() {
            slug.push(lower);
            prev_dash = false;
        } else if !prev_dash && !slug.is_empty() {
            slug.push('-');
            prev_dash = true;
        }
    }
    while slug.ends_with('-') {
        slug.pop();
    }
    if slug.is_empty() {
        "artis".to_string()
    } else {
        slug
    }
}

async fn resolve_or_create_artist(
    tx: &mut Transaction<'_, Sqlite>,
    artist_name: &str,
) -> Result<(String, String), AppError> {
    let existing: Option<(String, String)> =
        sqlx::query_as("SELECT id, name FROM artists WHERE lower(name) = lower(?1) LIMIT 1")
            .bind(artist_name)
            .fetch_optional(&mut **tx)
            .await?;

    if let Some(found) = existing {
        return Ok(found);
    }

    let id = Uuid::new_v4().to_string();
    let base_slug = slugify_name(artist_name);
    let slug_exists: Option<(String,)> =
        sqlx::query_as("SELECT id FROM artists WHERE slug = ?1 LIMIT 1")
            .bind(&base_slug)
            .fetch_optional(&mut **tx)
            .await?;

    let final_slug = if slug_exists.is_some() {
        format!("{base_slug}-{}", &id[..8])
    } else {
        base_slug
    };

    sqlx::query("INSERT INTO artists (id, name, slug) VALUES (?1, ?2, ?3)")
        .bind(&id)
        .bind(artist_name)
        .bind(&final_slug)
        .execute(&mut **tx)
        .await?;

    Ok((id, artist_name.to_string()))
}

async fn resolve_or_create_album(
    tx: &mut Transaction<'_, Sqlite>,
    artist_id: &str,
    album_title: &str,
    release_year: Option<i64>,
) -> Result<(String, String), AppError> {
    let existing: Option<(String, String)> = sqlx::query_as(
        "SELECT id, title FROM albums WHERE artist_id = ?1 AND lower(title) = lower(?2) LIMIT 1",
    )
    .bind(artist_id)
    .bind(album_title)
    .fetch_optional(&mut **tx)
    .await?;

    if let Some(found) = existing {
        return Ok(found);
    }

    let id = Uuid::new_v4().to_string();
    sqlx::query("INSERT INTO albums (id, artist_id, title, release_year) VALUES (?1, ?2, ?3, ?4)")
        .bind(&id)
        .bind(artist_id)
        .bind(album_title)
        .bind(release_year)
        .execute(&mut **tx)
        .await?;

    Ok((id, album_title.to_string()))
}

async fn cleanup_temp_file(path: Option<&Path>) {
    if let Some(p) = path {
        let _ = tokio::fs::remove_file(p).await;
    }
}

/// Streams a multipart upload to disk, validates audio format & metadata, persists the track,
/// and enforces mandatory ownership/Creative Commons license attribution.
pub async fn handle_audio_upload(
    pool: &SqlitePool,
    config: &AppConfig,
    uploader_id: &str,
    mut multipart: Multipart,
) -> Result<UploadTrackResponse, AppError> {
    storage::ensure_uploads_dir(&config.audio_dir)
        .map_err(|err| AppError::Internal(format!("Gagal menyiapkan direktori unggahan: {err}")))?;

    let mut fields = ParsedUploadFields::default();
    let track_id = Uuid::new_v4().to_string();

    while let Some(mut field) = multipart
        .next_field()
        .await
        .map_err(|err| AppError::BadRequest(format!("Data unggahan tidak valid: {err}")))?
    {
        let Some(name) = field.name().map(ToOwned::to_owned) else {
            continue;
        };

        if name == "file" {
            if fields.uploaded_path.is_some() {
                cleanup_temp_file(fields.uploaded_path.as_deref()).await;
                return Err(AppError::BadRequest(
                    "Hanya satu file audio yang dapat diunggah per permintaan".to_string(),
                ));
            }

            let ext_hint = normalize_audio_ext(field.file_name(), field.content_type());
            let staging_ext = ext_hint.unwrap_or("bin");
            let relative_key = format!("uploads/{track_id}.{staging_ext}");
            let Some(disk_path) =
                storage::resolve_safe_audio_path(&config.audio_dir, &relative_key)
            else {
                return Err(AppError::Internal(
                    "Jalur penyimpanan unggahan tidak valid".to_string(),
                ));
            };

            let mut file = tokio::fs::File::create(&disk_path)
                .await
                .map_err(|err| AppError::Internal(format!("Gagal menulis file audio: {err}")))?;

            let mut total_bytes: u64 = 0;
            loop {
                match field.chunk().await {
                    Ok(Some(chunk)) => {
                        total_bytes += chunk.len() as u64;
                        if total_bytes > config.max_upload_bytes {
                            drop(file);
                            cleanup_temp_file(Some(&disk_path)).await;
                            return Err(AppError::PayloadTooLarge(format!(
                                "Ukuran file melebihi batas maksimum {} MB",
                                config.max_upload_bytes / (1024 * 1024)
                            )));
                        }
                        if let Err(err) = file.write_all(&chunk).await {
                            drop(file);
                            cleanup_temp_file(Some(&disk_path)).await;
                            return Err(AppError::Internal(format!(
                                "Gagal menyimpan potongan audio: {err}"
                            )));
                        }
                    }
                    Ok(None) => break,
                    Err(err) => {
                        drop(file);
                        cleanup_temp_file(Some(&disk_path)).await;
                        return Err(AppError::BadRequest(format!(
                            "Gagal membaca stream file audio: {err}"
                        )));
                    }
                }
            }

            if let Err(err) = file.flush().await {
                cleanup_temp_file(Some(&disk_path)).await;
                return Err(AppError::Internal(format!(
                    "Gagal menyelesaikan penulisan file: {err}"
                )));
            }

            fields.uploaded_path = Some(disk_path);
            fields.uploaded_relative_key = Some(relative_key);
            fields.uploaded_ext_hint = ext_hint.map(ToOwned::to_owned);
            fields.file_size_bytes = total_bytes;
        } else {
            let value = field.text().await.map_err(|err| {
                AppError::BadRequest(format!("Gagal membaca kolom '{name}': {err}"))
            })?;
            match name.as_str() {
                "title" => fields.title = value,
                "artist_name" => fields.artist_name = value,
                "album_title" => {
                    let trimmed = value.trim();
                    if !trimmed.is_empty() {
                        fields.album_title = Some(trimmed.to_string());
                    }
                }
                "release_year" => {
                    let trimmed = value.trim();
                    if !trimmed.is_empty() {
                        let parsed = trimmed.parse::<i64>().map_err(|_| {
                            AppError::BadRequest("Tahun rilis harus berupa angka".to_string())
                        })?;
                        if !(1900..=2100).contains(&parsed) {
                            return Err(AppError::BadRequest(
                                "Tahun rilis harus antara 1900 dan 2100".to_string(),
                            ));
                        }
                        fields.release_year = Some(parsed);
                    }
                }
                "source_type" => fields.source_type = value.trim().to_string(),
                "license_name" => fields.license_name = value,
                "license_url" => {
                    let trimmed = value.trim();
                    if !trimmed.is_empty() {
                        fields.license_url = Some(trimmed.to_string());
                    }
                }
                "attribution_text" => fields.attribution_text = value,
                _ => {}
            }
        }
    }

    let uploaded_path = match fields.uploaded_path.clone() {
        Some(p) if fields.file_size_bytes > 0 => p,
        other => {
            cleanup_temp_file(other.as_deref()).await;
            return Err(AppError::BadRequest(
                "File audio wajib dilampirkan dan tidak boleh kosong".to_string(),
            ));
        }
    };

    let res =
        persist_validated_upload(pool, config, uploader_id, &track_id, &uploaded_path, fields)
            .await;
    if res.is_err() {
        cleanup_temp_file(Some(&uploaded_path)).await;
    }
    res
}

async fn persist_validated_upload(
    pool: &SqlitePool,
    config: &AppConfig,
    uploader_id: &str,
    track_id: &str,
    staging_path: &Path,
    fields: ParsedUploadFields,
) -> Result<UploadTrackResponse, AppError> {
    let title =
        validate_track_title(&fields.title).map_err(|err| AppError::BadRequest(err.to_string()))?;
    let artist_name = validate_artist_name(&fields.artist_name)
        .map_err(|err| AppError::BadRequest(err.to_string()))?;
    let album_title = match fields.album_title {
        Some(raw) => {
            Some(validate_album_title(&raw).map_err(|err| AppError::BadRequest(err.to_string()))?)
        }
        None => None,
    };

    let source_type = SourceType::parse(&fields.source_type).ok_or_else(|| {
        AppError::BadRequest(
            "Jenis sumber wajib dipilih: karya pribadi ('user_upload') atau Creative Commons ('creative_commons')"
                .to_string(),
        )
    })?;

    let attribution = validate_license_attribution(&LicenseAttribution {
        source_type,
        license_name: fields.license_name,
        license_url: fields.license_url,
        attribution_text: fields.attribution_text,
    })
    .map_err(|err| AppError::BadRequest(err.to_string()))?;

    let probed = probe_audio_file(staging_path, fields.uploaded_ext_hint).await?;
    let final_relative_key = format!("uploads/{track_id}.{}", probed.extension);
    let Some(final_disk_path) =
        storage::resolve_safe_audio_path(&config.audio_dir, &final_relative_key)
    else {
        return Err(AppError::Internal(
            "Jalur audio final tidak valid".to_string(),
        ));
    };

    if staging_path != final_disk_path {
        tokio::fs::rename(staging_path, &final_disk_path)
            .await
            .map_err(|err| AppError::Internal(format!("Gagal memindahkan file audio: {err}")))?;
    }

    let persist_result = async {
        let mut tx = pool.begin().await?;
        let (artist_id, artist_display) = resolve_or_create_artist(&mut tx, &artist_name).await?;
        let (album_id, album_display) = match album_title {
            Some(ref title_str) => {
                let (id, t) =
                    resolve_or_create_album(&mut tx, &artist_id, title_str, fields.release_year)
                        .await?;
                (Some(id), Some(t))
            }
            None => (None, None),
        };

        sqlx::query(
            r#"
            INSERT INTO tracks (
                id, title, artist_id, album_id, uploader_id, track_number,
                duration_ms, audio_path, mime_type, file_size_bytes,
                source_type, license_name, license_url, attribution_text
            )
            VALUES (?1, ?2, ?3, ?4, ?5, NULL, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13)
            "#,
        )
        .bind(track_id)
        .bind(&title)
        .bind(&artist_id)
        .bind(&album_id)
        .bind(uploader_id)
        .bind(probed.duration_ms)
        .bind(&final_relative_key)
        .bind(probed.mime_type)
        .bind(fields.file_size_bytes as i64)
        .bind(attribution.source_type.as_str())
        .bind(&attribution.license_name)
        .bind(&attribution.license_url)
        .bind(&attribution.attribution_text)
        .execute(&mut *tx)
        .await?;

        tx.commit().await?;

        Ok::<UploadTrackResponse, AppError>(UploadTrackResponse {
            track: TrackSummary {
                id: track_id.to_string(),
                title,
                artist_id,
                artist_name: artist_display,
                album_id,
                album_title: album_display,
                duration_ms: probed.duration_ms,
                license: attribution,
                provider: ProviderId::Local,
                external_id: None,
                origin_url: None,
                artwork_url: None,
                playback_kind: PlaybackKind::AudioStream,
                stream_url: Some(format!("/api/tracks/{track_id}/stream")),
                sources: Vec::new(),
            },
            stream_url: format!("/api/tracks/{track_id}/stream"),
        })
    }
    .await;

    if persist_result.is_err() {
        let _ = tokio::fs::remove_file(&final_disk_path).await;
    }

    persist_result
}

/// Deletes an uploaded track owned by `user_id` along with its stored audio file.
pub async fn delete_uploaded_track(
    pool: &SqlitePool,
    config: &AppConfig,
    user_id: &str,
    track_id: &str,
) -> Result<(), AppError> {
    let row: Option<(Option<String>, String)> =
        sqlx::query_as("SELECT uploader_id, audio_path FROM tracks WHERE id = ?1")
            .bind(track_id)
            .fetch_optional(pool)
            .await?;

    let Some((uploader_id, audio_path)) = row else {
        return Err(AppError::NotFound);
    };

    if uploader_id.as_deref() != Some(user_id) {
        return Err(AppError::Forbidden(
            "Anda hanya dapat menghapus lagu yang Anda unggah sendiri".to_string(),
        ));
    }

    sqlx::query("DELETE FROM tracks WHERE id = ?1")
        .bind(track_id)
        .execute(pool)
        .await?;

    if let Some(disk_path) = storage::resolve_safe_audio_path(&config.audio_dir, &audio_path) {
        let _ = tokio::fs::remove_file(disk_path).await;
    }

    Ok(())
}
