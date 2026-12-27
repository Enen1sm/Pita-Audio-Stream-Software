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
}
