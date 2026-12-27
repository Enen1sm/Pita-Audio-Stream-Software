//! Authentication module boundary (user accounts & HTTP-only sessions).
//! Full registration/login endpoints will be implemented in Phase 4.

use sqlx::SqlitePool;

/// Counts active registered users in the database.
pub async fn count_users(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    Ok(count)
}
