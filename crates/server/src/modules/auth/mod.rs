//! Authentication module boundary (user accounts & HTTP-only sessions).
//! Full registration/login endpoints will be implemented in Phase 4.

use sqlx::SqlitePool;

/// Canonical fallback user ID used for single-workspace local library storage before Phase 4 login.
pub const LOCAL_LISTENER_ID: &str = "local-listener";

/// Ensures the default local workspace user row exists so playlists, favorites, and play history
/// satisfy foreign key constraints seamlessly prior to multi-user authentication in Phase 4.
pub async fn resolve_active_user_id(pool: &SqlitePool) -> Result<String, sqlx::Error> {
    sqlx::query(
        r#"
        INSERT OR IGNORE INTO users (id, username, email, password_hash, display_name)
        VALUES (?1, 'pendengar', 'pendengar@pita.local', '!disabled-local-workspace!', 'Pendengar Lokal')
        "#,
    )
    .bind(LOCAL_LISTENER_ID)
    .execute(pool)
    .await?;

    Ok(LOCAL_LISTENER_ID.to_string())
}

/// Counts active registered users in the database.
pub async fn count_users(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    Ok(count)
}
