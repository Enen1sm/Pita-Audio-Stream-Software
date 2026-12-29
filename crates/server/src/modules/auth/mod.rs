//! Authentication module (Argon2id password hashing, HTTP-only sessions, Axum extractors).

use argon2::Argon2;
use argon2::password_hash::phc::PasswordHash;
use argon2::password_hash::{PasswordHasher, PasswordVerifier};
use axum::extract::FromRequestParts;
use axum::http::request::Parts;
use axum::http::{HeaderMap, HeaderValue, header};
use pita_shared::model::{LoginRequest, RegisterRequest, UserPublic};
use pita_shared::validation::{
    validate_display_name, validate_email, validate_password, validate_username,
};
use sqlx::{Row, SqlitePool};
use uuid::Uuid;

use crate::AppState;
use crate::error::AppError;

/// Name of the HTTP-only cookie carrying the opaque session identifier.
pub const SESSION_COOKIE_NAME: &str = "pita_session";

const SESSION_MAX_AGE_SECS: u64 = 14 * 24 * 60 * 60;

/// Authenticated listener extracted from a valid `pita_session` HTTP-only cookie.
#[derive(Debug, Clone)]
pub struct AuthUser(pub UserPublic);

/// Optional listener extracted when a session cookie is present and valid.
#[derive(Debug, Clone)]
pub struct OptionalAuthUser(pub Option<UserPublic>);

impl FromRequestParts<AppState> for OptionalAuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let Some(token) = extract_session_token(&parts.headers) else {
            return Ok(Self(None));
        };
        let user = resolve_session_user(&state.pool, &token).await?;
        Ok(Self(user))
    }
}

impl FromRequestParts<AppState> for AuthUser {
    type Rejection = AppError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let OptionalAuthUser(maybe_user) =
            OptionalAuthUser::from_request_parts(parts, state).await?;
        let user = maybe_user.ok_or_else(|| {
            AppError::Unauthorized("Silakan masuk terlebih dahulu untuk melanjutkan".to_string())
        })?;
        Ok(Self(user))
    }
}

/// Extracts the `pita_session` cookie value from HTTP request headers.
pub fn extract_session_token(headers: &HeaderMap) -> Option<String> {
    for value in headers.get_all(header::COOKIE) {
        let Ok(raw) = value.to_str() else {
            continue;
        };
        for pair in raw.split(';') {
            let trimmed = pair.trim();
            if let Some((name, token)) = trimmed.split_once('=')
                && name.trim() == SESSION_COOKIE_NAME
            {
                let token = token.trim();
                if !token.is_empty() && token.len() <= 128 {
                    return Some(token.to_string());
                }
            }
        }
    }
    None
}

/// Formats the `Set-Cookie` header value storing a newly issued session token.
pub fn build_session_cookie_header(token: &str, secure: bool) -> HeaderValue {
    let secure_attr = if secure { "; Secure" } else { "" };
    let raw = format!(
        "{SESSION_COOKIE_NAME}={token}; Path=/; HttpOnly; SameSite=Lax; Max-Age={SESSION_MAX_AGE_SECS}{secure_attr}"
    );
    HeaderValue::from_str(&raw).expect("session cookie header must be valid ASCII")
}

/// Formats the `Set-Cookie` header value that clears the session cookie immediately.
pub fn build_clear_cookie_header(secure: bool) -> HeaderValue {
    let secure_attr = if secure { "; Secure" } else { "" };
    let raw =
        format!("{SESSION_COOKIE_NAME}=; Path=/; HttpOnly; SameSite=Lax; Max-Age=0{secure_attr}");
    HeaderValue::from_str(&raw).expect("clear cookie header must be valid ASCII")
}

async fn hash_password(password: String) -> Result<String, AppError> {
    tokio::task::spawn_blocking(move || {
        Argon2::default()
            .hash_password(password.as_bytes())
            .map(|ph| ph.to_string())
            .map_err(|err| AppError::Internal(format!("Gagal mengenkripsi kata sandi: {err}")))
    })
    .await
    .map_err(|err| AppError::Internal(format!("Task hashing gagal: {err}")))?
}

async fn verify_password(password: String, stored_hash: String) -> Result<bool, AppError> {
    tokio::task::spawn_blocking(move || {
        let Ok(parsed) = PasswordHash::new(&stored_hash) else {
            return false;
        };
        Argon2::default()
            .verify_password(password.as_bytes(), &parsed)
            .is_ok()
    })
    .await
    .map_err(|err| AppError::Internal(format!("Task verifikasi sandi gagal: {err}")))
}

async fn create_session(pool: &SqlitePool, user_id: &str) -> Result<String, AppError> {
    let _ = sqlx::query(
        "DELETE FROM sessions WHERE expires_at <= strftime('%Y-%m-%dT%H:%M:%SZ', 'now')",
    )
    .execute(pool)
    .await;

    let token = format!("{}{}", Uuid::new_v4().simple(), Uuid::new_v4().simple());
    sqlx::query(
        r#"
        INSERT INTO sessions (id, user_id, expires_at)
        VALUES (?1, ?2, strftime('%Y-%m-%dT%H:%M:%SZ', 'now', '+14 days'))
        "#,
    )
    .bind(&token)
    .bind(user_id)
    .execute(pool)
    .await?;

    Ok(token)
}

/// Registers a new user account, hashes the password with Argon2id, and opens a session.
pub async fn register_user(
    pool: &SqlitePool,
    req: RegisterRequest,
) -> Result<(UserPublic, String), AppError> {
    let username =
        validate_username(&req.username).map_err(|err| AppError::BadRequest(err.to_string()))?;
    let email = validate_email(&req.email).map_err(|err| AppError::BadRequest(err.to_string()))?;
    let display_name = validate_display_name(&req.display_name)
        .map_err(|err| AppError::BadRequest(err.to_string()))?;
    validate_password(&req.password).map_err(|err| AppError::BadRequest(err.to_string()))?;

    let existing: Option<(String,)> =
        sqlx::query_as("SELECT id FROM users WHERE username = ?1 OR email = ?2 LIMIT 1")
            .bind(&username)
            .bind(&email)
            .fetch_optional(pool)
            .await?;
    if existing.is_some() {
        return Err(AppError::Conflict(
            "Username atau alamat email sudah terdaftar".to_string(),
        ));
    }

    let password_hash = hash_password(req.password).await?;
    let user_id = Uuid::new_v4().to_string();

    let insert_res = sqlx::query(
        r#"
        INSERT INTO users (id, username, email, password_hash, display_name)
        VALUES (?1, ?2, ?3, ?4, ?5)
        "#,
    )
    .bind(&user_id)
    .bind(&username)
    .bind(&email)
    .bind(&password_hash)
    .bind(&display_name)
    .execute(pool)
    .await;

    if let Err(err) = insert_res {
        if let sqlx::Error::Database(db_err) = &err
            && db_err.is_unique_violation()
        {
            return Err(AppError::Conflict(
                "Username atau alamat email sudah terdaftar".to_string(),
            ));
        }
        return Err(AppError::Database(err));
    }

    let token = create_session(pool, &user_id).await?;
    Ok((
        UserPublic {
            id: user_id,
            username,
            display_name,
        },
        token,
    ))
}

/// Verifies credentials (username or email + password) and opens a fresh session.
pub async fn login_user(
    pool: &SqlitePool,
    req: LoginRequest,
) -> Result<(UserPublic, String), AppError> {
    let identifier = req.identifier.trim().to_ascii_lowercase();
    if identifier.is_empty() || req.password.is_empty() {
        return Err(AppError::Unauthorized(
            "Username/email atau kata sandi salah".to_string(),
        ));
    }

    let row = sqlx::query(
        r#"
        SELECT id, username, display_name, password_hash
        FROM users
        WHERE username = ?1 OR email = ?1
        LIMIT 1
        "#,
    )
    .bind(&identifier)
    .fetch_optional(pool)
    .await?;

    let Some(row) = row else {
        return Err(AppError::Unauthorized(
            "Username/email atau kata sandi salah".to_string(),
        ));
    };

    let stored_hash: String = row.get("password_hash");
    if !verify_password(req.password, stored_hash).await? {
        return Err(AppError::Unauthorized(
            "Username/email atau kata sandi salah".to_string(),
        ));
    }

    let user = UserPublic {
        id: row.get("id"),
        username: row.get("username"),
        display_name: row.get("display_name"),
    };
    let token = create_session(pool, &user.id).await?;
    Ok((user, token))
}

/// Revokes a session token if it exists.
pub async fn logout_session(pool: &SqlitePool, token: &str) -> Result<(), AppError> {
    sqlx::query("DELETE FROM sessions WHERE id = ?1")
        .bind(token)
        .execute(pool)
        .await?;
    Ok(())
}

/// Resolves an active, unexpired session token into the corresponding user profile.
pub async fn resolve_session_user(
    pool: &SqlitePool,
    token: &str,
) -> Result<Option<UserPublic>, AppError> {
    let row = sqlx::query(
        r#"
        SELECT u.id, u.username, u.display_name
        FROM sessions s
        INNER JOIN users u ON u.id = s.user_id
        WHERE s.id = ?1
          AND s.expires_at > strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
        LIMIT 1
        "#,
    )
    .bind(token)
    .fetch_optional(pool)
    .await?;

    Ok(row.map(|r| UserPublic {
        id: r.get("id"),
        username: r.get("username"),
        display_name: r.get("display_name"),
    }))
}

/// Counts active registered users in the database.
pub async fn count_users(pool: &SqlitePool) -> Result<i64, sqlx::Error> {
    let (count,): (i64,) = sqlx::query_as("SELECT COUNT(*) FROM users")
        .fetch_one(pool)
        .await?;
    Ok(count)
}
