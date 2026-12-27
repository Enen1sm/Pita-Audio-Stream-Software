use axum::Json;
use axum::http::StatusCode;
use axum::response::{IntoResponse, Response};
use pita_shared::model::ApiErrorResponse;
use thiserror::Error;

/// Unified application error mapped cleanly to JSON HTTP responses.
#[derive(Debug, Error)]
pub enum AppError {
    #[error("Permintaan tidak valid: {0}")]
    BadRequest(String),
    #[error("Data tidak ditemukan")]
    NotFound,
    #[error("Kesalahan database")]
    Database(#[from] sqlx::Error),
    #[error("Kesalahan internal server")]
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, code, message) = match &self {
            Self::BadRequest(msg) => (StatusCode::BAD_REQUEST, "bad_request", msg.clone()),
            Self::NotFound => (
                StatusCode::NOT_FOUND,
                "not_found",
                "Data tidak ditemukan".to_string(),
            ),
            Self::Database(err) => {
                tracing::error!(error = %err, "database error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "database_error",
                    "Terjadi kesalahan pada penyimpanan data".to_string(),
                )
            }
            Self::Internal(msg) => {
                tracing::error!(error = %msg, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal_error",
                    "Terjadi kesalahan internal server".to_string(),
                )
            }
        };

        let body = ApiErrorResponse {
            code: code.to_string(),
            message,
        };
        (status, Json(body)).into_response()
    }
}
