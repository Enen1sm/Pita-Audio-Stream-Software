//! Audio storage module boundary.
//! Isolates disk storage operations from HTTP handlers so object storage can be swapped later.

use std::path::{Path, PathBuf};

/// Ensures the configured audio storage root exists on disk.
pub fn ensure_audio_dir(audio_dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(audio_dir)
}

/// Ensures the `uploads` subdirectory exists inside `audio_dir`.
pub fn ensure_uploads_dir(audio_dir: &Path) -> std::io::Result<PathBuf> {
    let dir = audio_dir.join("uploads");
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
}

/// Resolves a stored relative audio key safely inside `audio_dir`, preventing traversal.
pub fn resolve_safe_audio_path(audio_dir: &Path, relative_key: &str) -> Option<PathBuf> {
    if relative_key.is_empty()
        || relative_key.contains("..")
        || relative_key.starts_with('/')
        || relative_key.starts_with('\\')
    {
        return None;
    }
    Some(audio_dir.join(relative_key))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rejects_path_traversal_keys() {
        let base = Path::new("data/audio");
        assert!(resolve_safe_audio_path(base, "../secret.mp3").is_none());
        assert!(resolve_safe_audio_path(base, "/etc/passwd").is_none());
        assert!(resolve_safe_audio_path(base, "").is_none());
        assert_eq!(
            resolve_safe_audio_path(base, "tracks/sample.ogg"),
            Some(PathBuf::from("data/audio/tracks/sample.ogg"))
        );
    }
}
