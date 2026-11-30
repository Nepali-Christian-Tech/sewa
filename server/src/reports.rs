//! Reports of mistakes in public songs, and the missing-song log
//! (task 1b-09; routes in docs/DATA_SHAPES.md section 8).
//!
//! Anyone may send these, without an account. They hold no personal data,
//! and each address may send only a few per hour (counted in memory, like
//! the login limits; the address itself is never stored).

use std::time::Instant;

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::api::{ClientIp, ip_key};
use crate::app::AppState;
use crate::auth::CurrentAdmin;
use crate::error::ApiError;

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%SZ', 'now')";
pub const MAX_NOTE: usize = 1000;
pub const MAX_QUERY: usize = 100;
/// The log stops taking new search texts at this size (existing ones still count).
pub const MAX_MISSING_ROWS: i64 = 5000;
/// How many rows the admin lists show.
const LIST_LIMIT: i64 = 200;

/// Waits for the per-address limit, then counts this request.
fn limit(state: &AppState, what: &str, ip: ClientIp) -> Result<(), ApiError> {
    let key = format!("{what}:{}", ip_key(ip.0));
    let now = Instant::now();
    state
        .public_limiter
        .check(&key, now)
        .map_err(|retry_after_secs| ApiError::TooManyAttempts { retry_after_secs })?;
    state.public_limiter.record_failure(&key, now);
    Ok(())
}

/// Trimmed, NFC (hard rule 2), and inner runs of spaces made one.
fn clean(text: &str) -> String {
    let nfc: String = text.nfc().collect();
    nfc.split_whitespace().collect::<Vec<_>>().join(" ")
}

// --- Sending (public) ---

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ReportBody {
    song_id: String,
    /// The published version the person was looking at, if known.
    song_version: Option<u32>,
    note: String,
}

/// `POST /api/reports` `{ songId, songVersion?, note }` → 204. Only for
/// public songs; device songs never leave the device (hard rule 4).
pub async fn send_report(
    State(state): State<AppState>,
    ip: ClientIp,
    Json(body): Json<ReportBody>,
) -> Result<StatusCode, ApiError> {
    let note = body.note.trim().nfc().collect::<String>();
    if note.is_empty() || note.chars().count() > MAX_NOTE {
        return Err(ApiError::BadRequest(format!(
            "the note must be 1 to {MAX_NOTE} letters"
        )));
    }
    limit(&state, "report", ip)?;
    let song_id = body.song_id;
    let version = body.song_version;
    state
        .db
        .call(move |c| {
            let published: Option<i64> = c
                .query_row(
                    "SELECT 1 FROM songs WHERE id = ?1 AND published_version IS NOT NULL",
                    params![song_id],
                    |row| row.get(0),
                )
                .optional()?;
            if published.is_none() {
                return Ok(false);
            }
            c.execute(
                &format!(
                    "INSERT INTO reports (song_id, song_version, note, created_at) VALUES (?1, ?2, ?3, {NOW})"
                ),
                params![song_id, version, note],
            )?;
            Ok(true)
        })
        .await?
        .then_some(StatusCode::NO_CONTENT)
        .ok_or(ApiError::NotFound)
}

#[derive(Deserialize)]
pub struct MissingBody {
    query: String,
}

/// `POST /api/missing` `{ query }` → 204. Counts the search text.
pub async fn send_missing(
    State(state): State<AppState>,
    ip: ClientIp,
    Json(body): Json<MissingBody>,
) -> Result<StatusCode, ApiError> {
    let query = clean(&body.query).to_lowercase();
    if query.is_empty() || query.chars().count() > MAX_QUERY {
        return Err(ApiError::BadRequest(format!(
            "the search must be 1 to {MAX_QUERY} letters"
        )));
    }
    limit(&state, "missing", ip)?;
    state.db.call(move |c| count_missing(c, &query)).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// Adds one to the search's count (and shows it again if it was dismissed).
pub fn count_missing(conn: &Connection, query: &str) -> rusqlite::Result<()> {
    let updated = conn.execute(
        &format!(
            "UPDATE missing_searches SET count = count + 1, last_seen_at = {NOW}, dismissed_at = NULL WHERE query = ?1"
        ),
        params![query],
    )?;
    if updated == 0 {
        let rows: i64 =
            conn.query_row("SELECT count(*) FROM missing_searches", [], |r| r.get(0))?;
        if rows < MAX_MISSING_ROWS {
            conn.execute(
                &format!(
                    "INSERT INTO missing_searches (query, count, first_seen_at, last_seen_at) VALUES (?1, 1, {NOW}, {NOW})"
                ),
                params![query],
            )?;
        }
    }
    Ok(())
}

// --- Reading and handling (admins) ---

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Report {
    id: i64,
    song_id: String,
    /// The song's title now, or null if the song is gone.
    song_title: Option<String>,
    song_version: Option<u32>,
    note: String,
    created_at: String,
    resolved_at: Option<String>,
}

/// `GET /api/admin/reports` → open reports (oldest first), then the most
/// recently resolved ones.
pub async fn list_reports(
    _admin: CurrentAdmin,
    State(state): State<AppState>,
) -> Result<Json<Vec<Report>>, ApiError> {
    Ok(Json(state.db.call(reports).await?))
}

pub fn reports(conn: &Connection) -> rusqlite::Result<Vec<Report>> {
    let mut statement = conn.prepare(
        "SELECT r.id, r.song_id, json_extract(s.data, '$.title'), r.song_version, r.note, r.created_at, r.resolved_at
         FROM reports r LEFT JOIN songs s ON s.id = r.song_id
         ORDER BY r.resolved_at IS NOT NULL, CASE WHEN r.resolved_at IS NULL THEN r.created_at END, r.resolved_at DESC
         LIMIT ?1",
    )?;
    let rows = statement.query_map(params![LIST_LIMIT], |row| {
        Ok(Report {
            id: row.get(0)?,
            song_id: row.get(1)?,
            song_title: row.get(2)?,
            song_version: row.get(3)?,
            note: row.get(4)?,
            created_at: row.get(5)?,
            resolved_at: row.get(6)?,
        })
    })?;
    rows.collect()
}

/// `POST /api/admin/reports/{id}/resolve` → 204 (also when already resolved).
pub async fn resolve_report(
    CurrentAdmin(admin): CurrentAdmin,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let found = state
        .db
        .call(move |c| {
            c.execute(
                &format!(
                    "UPDATE reports SET resolved_at = coalesce(resolved_at, {NOW}), resolved_by = coalesce(resolved_by, ?2) WHERE id = ?1"
                ),
                params![id, admin.id],
            )
        })
        .await?;
    if found == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Missing {
    query: String,
    count: i64,
    last_seen_at: String,
}

/// `GET /api/admin/missing` → searches not dismissed, most asked for first.
pub async fn list_missing(
    _admin: CurrentAdmin,
    State(state): State<AppState>,
) -> Result<Json<Vec<Missing>>, ApiError> {
    let rows = state
        .db
        .call(|c| {
            let mut statement = c.prepare(
                "SELECT query, count, last_seen_at FROM missing_searches
                 WHERE dismissed_at IS NULL ORDER BY count DESC, last_seen_at DESC LIMIT ?1",
            )?;
            let rows = statement.query_map(params![LIST_LIMIT], |row| {
                Ok(Missing {
                    query: row.get(0)?,
                    count: row.get(1)?,
                    last_seen_at: row.get(2)?,
                })
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        })
        .await?;
    Ok(Json(rows))
}

/// `POST /api/admin/missing/dismiss` `{ query }` → 204: hidden until asked for again.
pub async fn dismiss_missing(
    _admin: CurrentAdmin,
    State(state): State<AppState>,
    Json(body): Json<MissingBody>,
) -> Result<StatusCode, ApiError> {
    let query = body.query;
    state
        .db
        .call(move |c| {
            c.execute(
                &format!("UPDATE missing_searches SET dismissed_at = {NOW} WHERE query = ?1"),
                params![query],
            )
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
