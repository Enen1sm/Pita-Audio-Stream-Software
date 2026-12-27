//! Pita backend library crate exposing application state, router construction, and modules.

pub mod config;
pub mod db;
pub mod error;
pub mod modules;
pub mod routes;

use sqlx::SqlitePool;

use crate::config::AppConfig;

/// Shared state injected into Axum handlers.
#[derive(Debug, Clone)]
pub struct AppState {
    pub pool: SqlitePool,
    pub config: AppConfig,
}

impl AppState {
    /// Creates a new application state instance.
    pub fn new(pool: SqlitePool, config: AppConfig) -> Self {
        Self { pool, config }
    }
}
