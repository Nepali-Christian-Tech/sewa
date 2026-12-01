//! The song API for editors (task 1b-03; routes in docs/DATA_SHAPES.md
//! section 8). Every route needs a login; publishing also needs a trusted
//! editor (others submit for approval: review.rs, task 1b-10).

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::{Deserialize, Serialize};
use songs::{Mode, Song, Songbook, normalize, validate};

use crate::app::AppState;
use crate::auth::CurrentEditor;
use crate::error::ApiError;
use crate::library;
use crate::songstore::{
    self, DetailsResult, ImportedDraft, SetDetailsError, SongRecord, SongSummary, StoreError,
    VersionInfo,
};

/// A song as the editor screen sends it. Every field may be missing, so a
/// draft can be saved with only a title; `version` and `updatedAt` are
/// set by the server and ignored here.
#[derive(Debug, Default, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct SongInput {
    id: Option<String>,
    title: String,
    title_roman: Option<String>,
    lang: Option<String>,
    songbooks: Vec<Songbook>,
    authors: Vec<String>,
    copyright: String,
    license: Option<String>,
    tags: Vec<String>,
    tune_url: Option<String>,
    key: Option<String>,
    lyrics: String,
    lyrics_roman: Option<String>,
    order: Vec<String>,
}

impl SongInput {
    /// The stored form: normalized, with an id made from the title if none
    /// was given, and checked as a draft.
    fn into_song(self) -> Result<Song, ApiError> {
        let explicit_id = self.id.filter(|id| !id.trim().is_empty());
        let mut song = normalize(Song {
            id: explicit_id.clone().unwrap_or_default(),
            title: self.title,
            title_roman: self.title_roman,
            lang: self.lang.unwrap_or_else(|| "ne".into()),
            songbooks: self.songbooks,
            authors: self.authors,
            copyright: self.copyright,
            license: self.license.unwrap_or_else(|| "unknown".into()),
            tags: self.tags,
            tune_url: self.tune_url,
            key: self.key,
            lyrics: self.lyrics,
            lyrics_roman: self.lyrics_roman,
            order: self.order,
            version: 0,
            updated_at: String::new(),
        });
        if explicit_id.is_none() {
            song.id = songs::id_for(&song);
        }
        validate(&song, Mode::Draft)?;
        Ok(song)
    }
}

impl From<StoreError> for ApiError {
    fn from(error: StoreError) -> Self {
        match error {
            StoreError::NotFound => ApiError::NotFound,
            StoreError::Exists => ApiError::SongExists,
            StoreError::Conflict(current) => ApiError::VersionConflict(current),
            StoreError::Sqlite(e) => ApiError::Internal(e.into()),
        }
    }
}

/// `GET /api/songs` → every song, drafts included, newest change first.
pub async fn list(
    _editor: CurrentEditor,
    State(state): State<AppState>,
) -> Result<Json<Vec<SongSummary>>, ApiError> {
    Ok(Json(state.db.call(songstore::list).await?))
}

/// `GET /api/songs/{id}` → the newest saved copy and its status.
pub async fn get(
    _editor: CurrentEditor,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<SongRecord>, ApiError> {
    state
        .db
        .call(move |c| songstore::get(c, &id))
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

/// `POST /api/songs` `{ song }` → a new draft (201).
#[derive(Deserialize)]
pub struct CreateBody {
    song: SongInput,
}

pub async fn create(
    CurrentEditor(editor): CurrentEditor,
    State(state): State<AppState>,
    Json(body): Json<CreateBody>,
) -> Result<(StatusCode, Json<SongRecord>), ApiError> {
    let song = body.song.into_song()?;
    let record = state
        .db
        .call(move |c| Ok(songstore::create(c, song, editor.id)))
        .await??;
    Ok((StatusCode::CREATED, Json(record)))
}

/// At most this many songs in one import request. The import screen sends
/// bigger imports in several requests, which also keeps each one under the
/// 1 MB body limit.
pub const MAX_IMPORT: usize = 100;

/// `POST /api/songs/import` `{ songs: [song, ...] }` → every song that
/// follows the draft rules becomes a new draft (task 1b-07). Ids are always
/// made by the server; if one is taken, `-2`, `-3`, ... is added, so an
/// import never changes an existing song. A song that breaks a rule is
/// reported in `failed` and the others are still imported.
#[derive(Deserialize)]
pub struct ImportBody {
    songs: Vec<SongInput>,
}

#[derive(Debug, Serialize)]
pub struct ImportReply {
    created: Vec<ImportedDraft>,
    failed: Vec<ImportFailure>,
}

#[derive(Debug, Serialize)]
pub struct ImportFailure {
    /// Position in the request's `songs`.
    index: usize,
    error: &'static str,
    field: &'static str,
}

pub async fn import(
    CurrentEditor(editor): CurrentEditor,
    State(state): State<AppState>,
    Json(body): Json<ImportBody>,
) -> Result<Json<ImportReply>, ApiError> {
    if body.songs.is_empty() || body.songs.len() > MAX_IMPORT {
        return Err(ApiError::BadRequest(format!(
            "send between 1 and {MAX_IMPORT} songs"
        )));
    }
    let mut ready = Vec::new();
    let mut failed = Vec::new();
    for (index, mut input) in body.songs.into_iter().enumerate() {
        input.id = None;
        match input.into_song() {
            Ok(song) => ready.push((index, song)),
            Err(ApiError::Invalid(invalid)) => failed.push(ImportFailure {
                index,
                error: "invalid",
                field: invalid.field,
            }),
            Err(other) => return Err(other),
        }
    }
    let created = state
        .db
        .call(move |c| songstore::import_drafts(c, ready, editor.id))
        .await?;
    Ok(Json(ImportReply { created, failed }))
}

/// `PUT /api/songs/{id}` `{ song, baseVersion }` → the new version, or 409
/// `version_conflict` with the current one if someone saved meanwhile.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct UpdateBody {
    song: SongInput,
    base_version: u32,
}

pub async fn update(
    CurrentEditor(editor): CurrentEditor,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<UpdateBody>,
) -> Result<Json<SongRecord>, ApiError> {
    let mut input = body.song;
    // The address decides which song is saved; the id cannot be changed this way.
    input.id = Some(id);
    let song = input.into_song()?;
    let base = body.base_version;
    let record = state
        .db
        .call(move |c| Ok(songstore::update(c, song, base, editor.id)))
        .await??;
    Ok(Json(record))
}

/// `POST /api/songs/details` `{ ids, change, onlyMissing, dryRun }`: sets
/// copyright, license, authors, or songbook on many songs at once (task
/// 1d-08). Each changed song gets a new version, all in one transaction.
/// Any editor may do it: like any save, it changes drafts, not the public
/// library. With `dryRun` nothing is saved; the reply says what would be.
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailsBody {
    ids: Vec<String>,
    change: songs::details::DetailsChange,
    #[serde(default)]
    only_missing: bool,
    #[serde(default)]
    dry_run: bool,
}

/// Enough for the whole library in one request (it has about 1,200 songs).
pub const MAX_DETAILS: usize = 2000;

pub async fn set_details(
    CurrentEditor(editor): CurrentEditor,
    State(state): State<AppState>,
    Json(body): Json<DetailsBody>,
) -> Result<Json<DetailsResult>, ApiError> {
    let mut ids = body.ids;
    // The same song chosen twice is changed once.
    ids.sort();
    ids.dedup();
    if ids.is_empty() || ids.len() > MAX_DETAILS {
        return Err(ApiError::BadRequest(format!(
            "send between 1 and {MAX_DETAILS} song ids"
        )));
    }
    if body.change.is_empty() {
        return Err(ApiError::BadRequest("the change sets nothing".into()));
    }
    if let Err(license) = body.change.license() {
        return Err(ApiError::BadRequest(format!("unknown license: {license}")));
    }
    let (change, only_missing, dry_run) = (body.change, body.only_missing, body.dry_run);
    // `move` hands ids and change to the database thread; they are not used here again.
    let result = state
        .db
        .call(move |c| {
            Ok(songstore::set_details(
                c,
                &ids,
                &change,
                only_missing,
                dry_run,
                editor.id,
            ))
        })
        .await?;
    match result {
        Ok(done) => Ok(Json(done)),
        Err(SetDetailsError::Invalid(invalid)) => Err(ApiError::Invalid(invalid)),
        Err(SetDetailsError::Sqlite(e)) => Err(ApiError::Internal(e.into())),
    }
}

/// `POST /api/songs/{id}/publish` `{ version }` → puts that version in the
/// public library and rebuilds the library files.
#[derive(Deserialize)]
pub struct PublishBody {
    version: u32,
}

pub async fn publish(
    CurrentEditor(editor): CurrentEditor,
    State(state): State<AppState>,
    Path(id): Path<String>,
    Json(body): Json<PublishBody>,
) -> Result<Json<SongRecord>, ApiError> {
    if !editor.trusted {
        return Err(ApiError::NeedsApproval);
    }
    // One publish at a time, so two rebuilds never write the files at once.
    let _guard = state.publish_lock.lock().await;

    let lookup = id.clone();
    let current = state
        .db
        .call(move |c| songstore::get(c, &lookup))
        .await?
        .ok_or(ApiError::NotFound)?;
    if current.version != body.version {
        return Err(ApiError::VersionConflict(Box::new(current)));
    }
    // A draft may be unfinished; the public library may not.
    validate(&current.song, Mode::Publish)?;

    let version = body.version;
    let record = state
        .db
        .call(move |c| Ok(songstore::publish(c, &id, version)))
        .await??;
    rebuild_library(&state).await?;
    Ok(Json(record))
}

/// Writes the library files from the published songs, with a new version.
pub async fn rebuild_library(state: &AppState) -> Result<(), ApiError> {
    let (songs, (version, now)) = state
        .db
        .call(|c| {
            Ok((
                songstore::published_songs(c)?,
                songstore::next_library_version(c)?,
            ))
        })
        .await?;
    let dir = state.library_dir.clone();
    tokio::task::spawn_blocking(move || library::write_library(&dir, songs, version, &now))
        .await
        .map_err(|_| ApiError::Storage("the library writer stopped".into()))?
        .map_err(|e| ApiError::Storage(format!("could not write the library files: {e}")))?;
    tracing::info!(version, "song library rebuilt");
    Ok(())
}

/// `GET /api/songs/{id}/versions` → the history, newest first.
pub async fn versions(
    _editor: CurrentEditor,
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Vec<VersionInfo>>, ApiError> {
    let list = state.db.call(move |c| songstore::versions(c, &id)).await?;
    if list.is_empty() {
        return Err(ApiError::NotFound);
    }
    Ok(Json(list))
}

/// `GET /api/songs/{id}/versions/{version}` → that version's song.
pub async fn version(
    _editor: CurrentEditor,
    State(state): State<AppState>,
    Path((id, version)): Path<(String, u32)>,
) -> Result<Json<Song>, ApiError> {
    state
        .db
        .call(move |c| songstore::version_data(c, &id, version))
        .await?
        .map(Json)
        .ok_or(ApiError::NotFound)
}

/// `POST /api/songs/{id}/restore/{version}` → that version saved again as
/// the newest (unpublished) version.
pub async fn restore(
    CurrentEditor(editor): CurrentEditor,
    State(state): State<AppState>,
    Path((id, version)): Path<(String, u32)>,
) -> Result<Json<SongRecord>, ApiError> {
    let record = state
        .db
        .call(move |c| Ok(songstore::restore(c, &id, version, editor.id)))
        .await??;
    Ok(Json(record))
}

#[cfg(test)]
#[path = "api_songs_tests.rs"]
mod tests;
