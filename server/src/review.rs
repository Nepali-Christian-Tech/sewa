//! Approval for new editors (task 1b-10; routes in docs/DATA_SHAPES.md
//! section 8).
//!
//! An untrusted editor's "Submit for approval" records which saved version
//! they want published. An admin approves it (that version goes live and
//! the library is rebuilt) or rejects it with a note. Admins can also mark
//! an editor trusted, after which they publish directly.

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use songs::{Mode, validate};

use crate::api_songs::rebuild_library;
use crate::app::AppState;
use crate::auth::{CurrentAdmin, CurrentEditor};
use crate::editors::{self, Role};
use crate::error::ApiError;
use crate::songstore::{self, SongRecord, StoreError};

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%SZ', 'now')";

#[derive(Deserialize)]
pub struct SubmitBody {
    version: u32,
}

/// `POST /api/songs/{id}/submit` `{ version }` → the song with its new
/// `review`. Like publishing, only the newest version can be submitted,
/// and it must pass the publish rules, so an admin is never asked to
/// approve something that cannot go live. Trusted editors may submit too
/// (to ask for a second look), though they can simply publish.
pub async fn submit(
    CurrentEditor(editor): CurrentEditor,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<SubmitBody>,
) -> Result<Json<SongRecord>, ApiError> {
    let lookup = id.clone();
    let current = state
        .db
        .call(move |c| songstore::get(c, &lookup))
        .await?
        .ok_or(ApiError::NotFound)?;
    if current.version != body.version {
        return Err(ApiError::VersionConflict(Box::new(current)));
    }
    validate(&current.song, Mode::Publish)?;
    let version = body.version;
    let record = state
        .db
        .call(move |c| Ok(submit_version(c, &id, version, editor.id)))
        .await??;
    Ok(Json(record))
}

/// Opens a request for `version`, closing any older open one as `replaced`.
pub fn submit_version(
    conn: &Connection,
    song_id: &str,
    version: u32,
    editor_id: i64,
) -> Result<SongRecord, StoreError> {
    let tx = conn.unchecked_transaction()?;
    tx.execute(
        &format!(
            "UPDATE pending_changes SET decision = 'replaced', decided_at = {NOW}
             WHERE song_id = ?1 AND decision IS NULL"
        ),
        params![song_id],
    )?;
    tx.execute(
        &format!(
            "INSERT INTO pending_changes (song_id, version, submitted_by, submitted_at)
             VALUES (?1, ?2, ?3, {NOW})"
        ),
        params![song_id, version, editor_id],
    )?;
    tx.commit()?;
    songstore::get(conn, song_id)?.ok_or(StoreError::NotFound)
}

/// One open request, for the admin's list.
#[derive(Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Pending {
    id: i64,
    song_id: String,
    /// The title in the submitted version.
    title: String,
    version: u32,
    /// What is live now (None: never published).
    published_version: Option<u32>,
    submitted_by: Option<String>,
    submitted_at: String,
}

/// `GET /api/admin/pending` → open requests, oldest first.
pub async fn list_pending(
    _admin: CurrentAdmin,
    State(state): State<AppState>,
) -> Result<Json<Vec<Pending>>, ApiError> {
    let rows = state
        .db
        .call(|c| {
            let mut statement = c.prepare(
                "SELECT p.id, p.song_id, json_extract(v.data, '$.title'), p.version,
                        s.published_version, e.email, p.submitted_at
                 FROM pending_changes p
                 JOIN songs s ON s.id = p.song_id
                 JOIN song_versions v ON v.song_id = p.song_id AND v.version = p.version
                 LEFT JOIN editors e ON e.id = p.submitted_by
                 WHERE p.decision IS NULL ORDER BY p.submitted_at, p.id",
            )?;
            let rows = statement.query_map([], |row| {
                Ok(Pending {
                    id: row.get(0)?,
                    song_id: row.get(1)?,
                    title: row.get(2)?,
                    version: row.get(3)?,
                    published_version: row.get(4)?,
                    submitted_by: row.get(5)?,
                    submitted_at: row.get(6)?,
                })
            })?;
            rows.collect::<rusqlite::Result<Vec<_>>>()
        })
        .await?;
    Ok(Json(rows))
}

/// An open request's song and version, or None if it is not open.
fn open_request(conn: &Connection, id: i64) -> rusqlite::Result<Option<(String, u32)>> {
    conn.query_row(
        "SELECT song_id, version FROM pending_changes WHERE id = ?1 AND decision IS NULL",
        params![id],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
    .optional()
}

/// `POST /api/admin/pending/{id}/approve` → 204: the submitted version goes
/// live (even if the editor has saved again since; the song then shows
/// "unpublished changes"), and the library files are rebuilt.
pub async fn approve(
    CurrentAdmin(admin): CurrentAdmin,
    State(state): State<AppState>,
    Path(id): Path<i64>,
) -> Result<StatusCode, ApiError> {
    let _guard = state.publish_lock.lock().await;
    let (song_id, version) = state
        .db
        .call(move |c| open_request(c, id))
        .await?
        .ok_or(ApiError::NotFound)?;
    let (lookup, v) = (song_id.clone(), version);
    let song = state
        .db
        .call(move |c| songstore::version_data(c, &lookup, v))
        .await?
        .ok_or(ApiError::NotFound)?;
    // Checked again: the rules may have changed since it was submitted.
    validate(&song, Mode::Publish)?;
    state
        .db
        .call(move |c| {
            let tx = c.unchecked_transaction()?;
            tx.execute(
                &format!(
                    "UPDATE pending_changes SET decision = 'approved', decided_by = ?2, decided_at = {NOW}
                     WHERE id = ?1"
                ),
                params![id, admin.id],
            )?;
            songstore::set_published(&tx, &song_id, version)?;
            tx.commit()
        })
        .await?;
    rebuild_library(&state).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize, Default)]
#[serde(default)]
pub struct RejectBody {
    note: String,
}

/// `POST /api/admin/pending/{id}/reject` `{ note }` → 204. The editor sees
/// the note on the song.
pub async fn reject(
    CurrentAdmin(admin): CurrentAdmin,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<RejectBody>,
) -> Result<StatusCode, ApiError> {
    let note = body.note.trim().to_string();
    if note.chars().count() > 1000 {
        return Err(ApiError::BadRequest("the note is too long".into()));
    }
    let changed = state
        .db
        .call(move |c| {
            c.execute(
                &format!(
                    "UPDATE pending_changes SET decision = 'rejected', decided_by = ?2, decided_at = {NOW}, note = ?3
                     WHERE id = ?1 AND decision IS NULL"
                ),
                params![id, admin.id, (!note.is_empty()).then_some(note)],
            )
        })
        .await?;
    if changed == 0 {
        return Err(ApiError::NotFound);
    }
    Ok(StatusCode::NO_CONTENT)
}

#[derive(Deserialize)]
pub struct TrustBody {
    trusted: bool,
}

/// `PUT /api/admin/editors/{id}/trust` `{ trusted }` → 204. Admins are
/// always trusted, so only editors can be changed.
pub async fn set_trust(
    _admin: CurrentAdmin,
    State(state): State<AppState>,
    Path(id): Path<i64>,
    Json(body): Json<TrustBody>,
) -> Result<StatusCode, ApiError> {
    let editor = state
        .db
        .call(move |c| editors::editor_by_id(c, id))
        .await?
        .filter(|e| e.disabled_at.is_none())
        .ok_or(ApiError::NotFound)?;
    if editor.role == Role::Admin {
        return Err(ApiError::BadRequest("admins are always trusted".into()));
    }
    let trusted = body.trusted;
    state
        .db
        .call(move |c| {
            c.execute(
                "UPDATE editors SET trusted = ?2 WHERE id = ?1",
                params![id, i64::from(trusted)],
            )
        })
        .await?;
    Ok(StatusCode::NO_CONTENT)
}
