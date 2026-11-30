//! API errors: one type for every handler, turned into a JSON reply
//! `{ "error": "<code>", "message": "<text>" }` with the right status.
//! The `error` code is for the app (it picks a translated message); the
//! `message` is English, for people reading logs or using curl.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Json, Response};
use serde_json::json;
use thiserror::Error;

use crate::db::DbError;

#[derive(Debug, Error)]
pub enum ApiError {
    #[error("{0}")]
    BadRequest(String),
    #[error("not logged in")]
    NotLoggedIn,
    #[error("wrong email or password")]
    WrongLogin,
    #[error("only an admin may do this")]
    Forbidden,
    #[error("not found")]
    NotFound,
    #[error("this invitation is not valid: it is unknown, already used, or expired")]
    InviteInvalid,
    #[error("an editor with this email already exists")]
    EmailTaken,
    #[error("too many attempts; try again in {retry_after_secs} seconds")]
    TooManyAttempts { retry_after_secs: u64 },
    /// Something went wrong on our side. The details go to the log only.
    #[error("internal error")]
    Internal(#[from] DbError),
}

impl ApiError {
    fn status_and_code(&self) -> (StatusCode, &'static str) {
        match self {
            ApiError::BadRequest(_) => (StatusCode::BAD_REQUEST, "bad_request"),
            ApiError::NotLoggedIn => (StatusCode::UNAUTHORIZED, "not_logged_in"),
            ApiError::WrongLogin => (StatusCode::UNAUTHORIZED, "wrong_login"),
            ApiError::Forbidden => (StatusCode::FORBIDDEN, "forbidden"),
            ApiError::NotFound => (StatusCode::NOT_FOUND, "not_found"),
            ApiError::InviteInvalid => (StatusCode::BAD_REQUEST, "invite_invalid"),
            ApiError::EmailTaken => (StatusCode::CONFLICT, "email_taken"),
            ApiError::TooManyAttempts { .. } => {
                (StatusCode::TOO_MANY_REQUESTS, "too_many_attempts")
            }
            ApiError::Internal(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
        }
    }
}

impl IntoResponse for ApiError {
    fn into_response(self) -> Response {
        let (status, code) = self.status_and_code();
        if let ApiError::Internal(error) = &self {
            tracing::error!(%error, "request failed");
        }
        let mut response = (
            status,
            Json(json!({ "error": code, "message": self.to_string() })),
        )
            .into_response();
        if let ApiError::TooManyAttempts { retry_after_secs } = self {
            response
                .headers_mut()
                .insert("retry-after", retry_after_secs.into());
        }
        response
    }
}
