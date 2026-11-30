//! API errors: one type for every handler, turned into a JSON reply
//! `{ "error": "<code>", "message": "<text>" }` with the right status.
//! The `error` code is for the app (it picks a translated message); the
//! `message` is English, for people reading logs or using curl.

use axum::http::StatusCode;
use axum::response::{IntoResponse, Json, Response};
use serde_json::json;
use thiserror::Error;

use crate::db::DbError;
use crate::songstore::SongRecord;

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
    /// A song breaks one of the rules in the songs crate.
    #[error("{0}")]
    Invalid(#[from] songs::Invalid),
    #[error("a song with this id already exists")]
    SongExists,
    /// Saved or published by someone else meanwhile; carries their version.
    #[error("this song was changed by someone else; look at their version first")]
    VersionConflict(Box<SongRecord>),
    #[error("a new editor's changes need an admin's approval before they are published")]
    NeedsApproval,
    /// Something with this name or key exists already.
    #[error("this already exists")]
    Conflict,
    /// The server is at a capacity limit (for example, live sessions).
    #[error("the server is busy; try again in a few minutes")]
    Busy,
    /// A file could not be written (the library files). Details go to the log.
    #[error("internal error")]
    Storage(String),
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
            ApiError::Invalid(_) => (StatusCode::BAD_REQUEST, "invalid"),
            ApiError::SongExists => (StatusCode::CONFLICT, "song_exists"),
            ApiError::VersionConflict(_) => (StatusCode::CONFLICT, "version_conflict"),
            ApiError::NeedsApproval => (StatusCode::FORBIDDEN, "needs_approval"),
            ApiError::Busy => (StatusCode::SERVICE_UNAVAILABLE, "busy"),
            ApiError::Conflict => (StatusCode::CONFLICT, "conflict"),
            ApiError::Storage(_) => (StatusCode::INTERNAL_SERVER_ERROR, "internal"),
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
        if let ApiError::Storage(error) = &self {
            tracing::error!(%error, "request failed");
        }
        let mut body = json!({ "error": code, "message": self.to_string() });
        // Extra details the editor screen needs to explain the problem.
        match &self {
            ApiError::Invalid(invalid) => body["field"] = json!(invalid.field),
            ApiError::VersionConflict(current) => body["current"] = json!(current),
            _ => {}
        }
        let mut response = (status, Json(body)).into_response();
        if let ApiError::TooManyAttempts { retry_after_secs } = self {
            response
                .headers_mut()
                .insert("retry-after", retry_after_secs.into());
        }
        response
    }
}
