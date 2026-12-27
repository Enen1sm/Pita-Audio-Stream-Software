use std::path::Path;

use sqlx::SqlitePool;
use sqlx::sqlite::{SqliteConnectOptions, SqlitePoolOptions};
use std::str::FromStr;

/// Initializes the SQLite connection pool, ensures parent directory exists for file-backed DBs,
/// and applies pending SQLx migrations.
pub async fn init_pool_and_migrate(database_url: &str) -> Result<SqlitePool, sqlx::Error> {
    if let Some(file_part) = database_url.strip_prefix("sqlite://") {
        let path_str = file_part.split('?').next().unwrap_or("");
        if !path_str.is_empty() && path_str != ":memory:" {
            let db_path = Path::new(path_str);
            if let Some(parent) = db_path.parent()
                && !parent.as_os_str().is_empty()
            {
                let _ = std::fs::create_dir_all(parent);
            }
        }
    }

    let options = SqliteConnectOptions::from_str(database_url)?
        .create_if_missing(true)
        .foreign_keys(true);

    let pool = SqlitePoolOptions::new()
        .max_connections(8)
        .connect_with(options)
        .await?;

    sqlx::migrate!("./migrations").run(&pool).await?;

    Ok(pool)
}
