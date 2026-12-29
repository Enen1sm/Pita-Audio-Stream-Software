//! Pita backend library crate exposing application state, router construction, and modules.

pub mod config;
pub mod db;
pub mod error;
pub mod modules;
pub mod routes;

use std::sync::Arc;

use sqlx::SqlitePool;

use crate::config::AppConfig;
use crate::modules::providers::registry::ProviderRegistry;

/// Shared state injected into Axum handlers.
#[derive(Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: AppConfig,
    pub providers: Arc<ProviderRegistry>,
}

impl AppState {
    /// Creates a new application state instance with providers configured from `config`.
    pub fn new(pool: SqlitePool, config: AppConfig) -> Self {
        let providers = Arc::new(ProviderRegistry::from_config(pool.clone(), &config));
        Self {
            pool,
            config,
            providers,
        }
    }

    /// Creates an application state with an explicit provider registry (useful for mock tests).
    pub fn with_providers(
        pool: SqlitePool,
        config: AppConfig,
        providers: Arc<ProviderRegistry>,
    ) -> Self {
        Self {
            pool,
            config,
            providers,
        }
    }
}
