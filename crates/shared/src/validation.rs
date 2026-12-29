use thiserror::Error;

use crate::model::{LicenseAttribution, SourceType};

/// Domain validation errors shared across client and server.
#[derive(Debug, Error, PartialEq, Eq)]
pub enum ValidationError {
    #[error("Judul lagu tidak boleh kosong atau melebihi 200 karakter")]
    InvalidTrackTitle,
    #[error("Judul playlist tidak boleh kosong atau melebihi 120 karakter")]
    InvalidPlaylistTitle,
    #[error("Nama lisensi wajib diisi")]
    MissingLicenseName,
    #[error("Teks atribusi sumber/lisensi wajib diisi")]
    MissingAttributionText,
    #[error("URL lisensi tidak valid (harus diawali http:// atau https://)")]
    InvalidLicenseUrl,
    #[error("Username harus 3–32 karakter huruf kecil, angka, '-', atau '_'")]
    InvalidUsername,
    #[error("Alamat email tidak valid")]
    InvalidEmail,
    #[error("Nama tampilan tidak boleh kosong atau melebihi 80 karakter")]
    InvalidDisplayName,
    #[error("Kata sandi harus terdiri dari 8–128 karakter")]
    InvalidPassword,
    #[error("Nama artis tidak boleh kosong atau melebihi 120 karakter")]
    InvalidArtistName,
    #[error("Judul album tidak boleh kosong atau melebihi 160 karakter")]
    InvalidAlbumTitle,
}

/// Validates and normalizes an account username (3–32 ASCII `[a-z0-9_-]`).
pub fn validate_username(raw: &str) -> Result<String, ValidationError> {
    let normalized = raw.trim().to_ascii_lowercase();
    let len = normalized.len();
    if !(3..=32).contains(&len) {
        return Err(ValidationError::InvalidUsername);
    }
    let bytes = normalized.as_bytes();
    let valid_edge = |b: u8| b.is_ascii_lowercase() || b.is_ascii_digit();
    if !valid_edge(bytes[0]) || !valid_edge(bytes[len - 1]) {
        return Err(ValidationError::InvalidUsername);
    }
    if !bytes
        .iter()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || *b == b'-' || *b == b'_')
    {
        return Err(ValidationError::InvalidUsername);
    }
    Ok(normalized)
}

/// Validates and normalizes an account email address.
pub fn validate_email(raw: &str) -> Result<String, ValidationError> {
    let normalized = raw.trim().to_ascii_lowercase();
    if normalized.is_empty() || normalized.len() > 120 || normalized.contains(char::is_whitespace) {
        return Err(ValidationError::InvalidEmail);
    }
    let mut parts = normalized.split('@');
    let local = parts.next().unwrap_or_default();
    let domain = parts.next().unwrap_or_default();
    if parts.next().is_some()
        || local.is_empty()
        || domain.is_empty()
        || !domain.contains('.')
        || domain.starts_with('.')
        || domain.ends_with('.')
    {
        return Err(ValidationError::InvalidEmail);
    }
    Ok(normalized)
}

/// Validates an account display name before persistence.
pub fn validate_display_name(raw: &str) -> Result<String, ValidationError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 80 {
        return Err(ValidationError::InvalidDisplayName);
    }
    Ok(trimmed.to_string())
}

/// Validates a plaintext password length (8–128 characters).
pub fn validate_password(raw: &str) -> Result<(), ValidationError> {
    let len = raw.chars().count();
    if !(8..=128).contains(&len) {
        return Err(ValidationError::InvalidPassword);
    }
    Ok(())
}

/// Validates an artist name before persistence or upload.
pub fn validate_artist_name(raw: &str) -> Result<String, ValidationError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 120 {
        return Err(ValidationError::InvalidArtistName);
    }
    Ok(trimmed.to_string())
}

/// Validates an optional album title before persistence or upload.
pub fn validate_album_title(raw: &str) -> Result<String, ValidationError> {
    let trimmed = raw.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 160 {
        return Err(ValidationError::InvalidAlbumTitle);
    }
    Ok(trimmed.to_string())
}

/// Validates a track title before persistence or submission.
pub fn validate_track_title(title: &str) -> Result<String, ValidationError> {
    let trimmed = title.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 200 {
        return Err(ValidationError::InvalidTrackTitle);
    }
    Ok(trimmed.to_string())
}

/// Validates a playlist title before persistence or submission.
pub fn validate_playlist_title(title: &str) -> Result<String, ValidationError> {
    let trimmed = title.trim();
    if trimmed.is_empty() || trimmed.chars().count() > 120 {
        return Err(ValidationError::InvalidPlaylistTitle);
    }
    Ok(trimmed.to_string())
}

/// Validates mandatory ownership or Creative Commons license attribution metadata.
pub fn validate_license_attribution(
    attribution: &LicenseAttribution,
) -> Result<LicenseAttribution, ValidationError> {
    let license_name = attribution.license_name.trim();
    if license_name.is_empty() {
        return Err(ValidationError::MissingLicenseName);
    }

    let attribution_text = attribution.attribution_text.trim();
    if attribution_text.is_empty() {
        return Err(ValidationError::MissingAttributionText);
    }

    let license_url = match &attribution.license_url {
        Some(raw) if !raw.trim().is_empty() => {
            let trimmed = raw.trim();
            if !(trimmed.starts_with("https://") || trimmed.starts_with("http://")) {
                return Err(ValidationError::InvalidLicenseUrl);
            }
            Some(trimmed.to_string())
        }
        _ => {
            if attribution.source_type == SourceType::CreativeCommons {
                // Creative Commons releases should ideally carry a canonical deed URL,
                // while personal uploads may omit it.
                None
            } else {
                None
            }
        }
    };

    Ok(LicenseAttribution {
        source_type: attribution.source_type.clone(),
        license_name: license_name.to_string(),
        license_url,
        attribution_text: attribution_text.to_string(),
    })
}

/// Formats millisecond durations into `MM:SS` or `HH:MM:SS` for tabular timecodes.
pub fn format_duration_mmss(duration_ms: i64) -> String {
    let total_secs = (duration_ms.max(0)) / 1000;
    let hours = total_secs / 3600;
    let mins = (total_secs % 3600) / 60;
    let secs = total_secs % 60;
    if hours > 0 {
        format!("{hours:02}:{mins:02}:{secs:02}")
    } else {
        format!("{mins:02}:{secs:02}")
    }
}

/// Percent-encodes a UTF-8 string for safe inclusion as a URL query value.
pub fn encode_query_component(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for byte in input.as_bytes() {
        match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                out.push(*byte as char);
            }
            b' ' => out.push_str("%20"),
            other => {
                use std::fmt::Write;
                let _ = write!(out, "%{other:02X}");
            }
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_durations_cleanly() {
        assert_eq!(format_duration_mmss(-100), "00:00");
        assert_eq!(format_duration_mmss(0), "00:00");
        assert_eq!(format_duration_mmss(65_000), "01:05");
        assert_eq!(format_duration_mmss(3_661_000), "01:01:01");
    }

    #[test]
    fn validates_track_titles() {
        assert_eq!(
            validate_track_title("  Pita Kaset Malam  "),
            Ok("Pita Kaset Malam".to_string())
        );
        assert_eq!(
            validate_track_title("   "),
            Err(ValidationError::InvalidTrackTitle)
        );
    }

    #[test]
    fn validates_license_attribution() {
        let valid = LicenseAttribution {
            source_type: SourceType::CreativeCommons,
            license_name: "CC BY 4.0".to_string(),
            license_url: Some("https://creativecommons.org/licenses/by/4.0/".to_string()),
            attribution_text: "Rekaman oleh Musisi Contoh (CC BY 4.0)".to_string(),
        };
        assert!(validate_license_attribution(&valid).is_ok());

        let invalid_url = LicenseAttribution {
            license_url: Some("javascript:alert(1)".to_string()),
            ..valid
        };
        assert_eq!(
            validate_license_attribution(&invalid_url),
            Err(ValidationError::InvalidLicenseUrl)
        );
    }

    #[test]
    fn percent_encodes_query_components() {
        assert_eq!(
            encode_query_component("kaset & pita #1"),
            "kaset%20%26%20pita%20%231"
        );
        assert_eq!(encode_query_component("CC-BY_4.0~id"), "CC-BY_4.0~id");
    }

    #[test]
    fn validates_auth_and_upload_fields() {
        assert_eq!(
            validate_username("  Arsip_Kaset-01 "),
            Ok("arsip_kaset-01".to_string())
        );
        assert_eq!(
            validate_username("_bad"),
            Err(ValidationError::InvalidUsername)
        );
        assert_eq!(
            validate_username("ab"),
            Err(ValidationError::InvalidUsername)
        );

        assert_eq!(
            validate_email("  Pendengar@Pita.ID "),
            Ok("pendengar@pita.id".to_string())
        );
        assert_eq!(
            validate_email("bukan-email"),
            Err(ValidationError::InvalidEmail)
        );

        assert!(validate_password("rahasia12").is_ok());
        assert_eq!(
            validate_password("pendek"),
            Err(ValidationError::InvalidPassword)
        );

        assert_eq!(
            validate_display_name("  Kaset Indie  "),
            Ok("Kaset Indie".to_string())
        );
        assert_eq!(
            validate_artist_name("  Proyek Nada "),
            Ok("Proyek Nada".to_string())
        );
        assert_eq!(
            validate_album_title("  Album Sisi A "),
            Ok("Album Sisi A".to_string())
        );
    }
}
