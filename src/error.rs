//! Shared HTTP error type with a consistent JSON response shape.

use axum::{
    http::StatusCode,
    response::{IntoResponse, Response},
    Json,
};
use serde_json::json;

/// A request-handling error that renders as `{"error": "<message>"}` with an
/// appropriate status code. Internal errors are logged and their detail is *not*
/// leaked to the client.
#[derive(Debug, thiserror::Error)]
#[non_exhaustive]
pub enum AppError {
    /// The requested resource does not exist — renders `404 Not Found`.
    #[error("not found")]
    NotFound,

    /// The request was malformed; the message is surfaced to the client as `400 Bad Request`.
    #[error("{0}")]
    BadRequest(String),

    /// The caller is not authenticated/authorized — renders `401 Unauthorized`.
    #[error("unauthorized")]
    Unauthorized,

    /// An unexpected internal failure. The underlying error is logged server-side and
    /// the client receives a generic message.
    #[error("internal error")]
    Internal(#[from] anyhow::Error),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match &self {
            AppError::NotFound => (StatusCode::NOT_FOUND, self.to_string()),
            AppError::BadRequest(_) => (StatusCode::BAD_REQUEST, self.to_string()),
            AppError::Unauthorized => (StatusCode::UNAUTHORIZED, self.to_string()),
            AppError::Internal(err) => {
                tracing::error!(error = ?err, "internal error");
                (
                    StatusCode::INTERNAL_SERVER_ERROR,
                    "internal error".to_string(),
                )
            }
        };
        (status, Json(json!({ "error": message }))).into_response()
    }
}

/// Convenience result alias for handlers returning [`AppError`].
pub type AppResult<T> = Result<T, AppError>;
