//! The song API for editors (task 1b-03; routes in docs/DATA_SHAPES.md
//! section 8). Every route needs a login; publishing also needs a trusted
//! editor until the approval queue arrives (task 1b-10).

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use serde::Deserialize;
use songs::{Mode, Song, Songbook, normalize, validate};

use crate::app::AppState;
use crate::auth::CurrentEditor;
use crate::error::ApiError;
use crate::library;
use crate::songstore::{self, SongRecord, SongSummary, StoreError, VersionInfo};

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
