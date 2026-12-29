use std::env;
use std::path::PathBuf;

/// Runtime configuration loaded from environment variables with safe local defaults.
#[derive(Debug, Clone)]
pub struct AppConfig {
    pub host: String,
    pub port: u16,
    pub database_url: String,
    pub audio_dir: PathBuf,
    pub static_dir: PathBuf,
    pub cors_origin: String,
    pub max_upload_bytes: u64,
    pub seed_demo: bool,
    pub cookie_secure: bool,
}

impl AppConfig {
    /// Loads configuration from environment variables, applying development defaults where unset.
    pub fn from_env() -> Self {
        let host = env::var("PITA_HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
        let port = env::var("PITA_PORT")
            .ok()
            .and_then(|v| v.parse::<u16>().ok())
            .unwrap_or(3000);
        let database_url = env::var("DATABASE_URL")
            .unwrap_or_else(|_| "sqlite://data/pita.db?mode=rwc".to_string());
        let audio_dir =
            PathBuf::from(env::var("PITA_AUDIO_DIR").unwrap_or_else(|_| "data/audio".to_string()));
        let static_dir = PathBuf::from(
            env::var("PITA_STATIC_DIR").unwrap_or_else(|_| "crates/web/dist".to_string()),
        );
        let cors_origin =
            env::var("PITA_CORS_ORIGIN").unwrap_or_else(|_| "http://127.0.0.1:8080".to_string());
        let max_upload_bytes = env::var("PITA_MAX_UPLOAD_BYTES")
            .ok()
            .and_then(|v| v.parse::<u64>().ok())
            .unwrap_or(52_428_800);
        let seed_demo = env::var("PITA_SEED_DEMO")
            .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"))
            .unwrap_or(false);
        let cookie_secure = env::var("PITA_COOKIE_SECURE")
            .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes"))
            .unwrap_or(false);

        Self {
            host,
            port,
            database_url,
            audio_dir,
            static_dir,
            cors_origin,
            max_upload_bytes,
            seed_demo,
            cookie_secure,
        }
    }
}
