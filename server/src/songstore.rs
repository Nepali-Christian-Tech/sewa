//! Songs in SQLite: saving with a version check, publishing, history.
//! Plain functions that take a connection; handlers run them through
//! `Db::call`. The songs given here are already normalized and checked
//! (songs::normalize and songs::validate).

use rusqlite::{Connection, OptionalExtension, params};
use serde::Serialize;
use songs::Song;

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%SZ', 'now')";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    /// Never published.
    Draft,
    /// The newest saved version is the one in the public library.
    Published,
    /// Published, and saved again since: the library has an older version.
    Changed,
}

/// A song as editors see it: the newest saved copy and where it stands.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SongRecord {
    pub song: Song,
    pub version: u32,
    pub published_version: Option<u32>,
    pub status: Status,
    /// Email of the editor who saved last (None for imported songs).
    pub updated_by: Option<String>,
    pub updated_at: String,
    /// The latest approval request for this song, if any (task 1b-10).
    pub review: Option<Review>,
}

/// An approval request and what became of it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Review {
    pub id: i64,
    pub version: u32,
    /// `pending`, `approved`, `rejected`, or `replaced` (by a newer request or a publish).
    pub state: String,
    pub submitted_by: Option<String>,
    pub submitted_at: String,
    pub decided_at: Option<String>,
    /// The admin's reason, on reject.
    pub note: Option<String>,
}

/// The latest request for `song_id`.
pub fn latest_review(conn: &Connection, song_id: &str) -> rusqlite::Result<Option<Review>> {
    conn.query_row(
        "SELECT p.id, p.version, coalesce(p.decision, 'pending'), e.email, p.submitted_at, p.decided_at, p.note
         FROM pending_changes p LEFT JOIN editors e ON e.id = p.submitted_by
         WHERE p.song_id = ?1 ORDER BY p.id DESC LIMIT 1",
        params![song_id],
        |row| {
            Ok(Review {
                id: row.get(0)?,
                version: row.get(1)?,
                state: row.get(2)?,
                submitted_by: row.get(3)?,
                submitted_at: row.get(4)?,
                decided_at: row.get(5)?,
                note: row.get(6)?,
            })
        },
    )
    .optional()
}

/// One row of the editors' song list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SongSummary {
    pub id: String,
    pub title: String,
    /// Shown under the title in the list (task 1d-07). Older songs may lack it.
    pub title_roman: Option<String>,
    pub number: Option<String>,
    pub status: Status,
    pub version: u32,
    /// Email of the editor who saved the newest version; None for imported songs.
    pub updated_by: Option<String>,
    pub updated_at: String,
    /// Waiting for an admin's approval.
    pub pending: bool,
    /// The license and whether a copyright line exists, so the list can
    /// show which songs cannot be published yet (task 1d-08).
    pub license: String,
    pub has_copyright: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub version: u32,
    pub edited_by: Option<String>,
    pub edited_at: String,
    pub published: bool,
}

#[derive(Debug)]
pub enum StoreError {
    NotFound,
    /// A song with this id exists already (on create).
    Exists,
    /// Someone saved or published a different version meanwhile.
    Conflict(Box<SongRecord>),
    Sqlite(rusqlite::Error),
}

impl From<rusqlite::Error> for StoreError {
    fn from(error: rusqlite::Error) -> Self {
        StoreError::Sqlite(error)
    }
}

fn status(version: u32, published: Option<u32>) -> Status {
    match published {
        None => Status::Draft,
        Some(p) if p == version => Status::Published,
        Some(_) => Status::Changed,
    }
}

fn to_json(song: &Song) -> String {
    serde_json::to_string(song).expect("a Song always serializes")
}

fn from_json(text: &str) -> rusqlite::Result<Song> {
    serde_json::from_str(text).map_err(|e| {
        rusqlite::Error::FromSqlConversionFailure(0, rusqlite::types::Type::Text, Box::new(e))
    })
}

pub fn get(conn: &Connection, id: &str) -> rusqlite::Result<Option<SongRecord>> {
    let review = latest_review(conn, id)?;
    conn.query_row(
        "SELECT s.data, s.version, s.published_version, e.email, s.updated_at
         FROM songs s LEFT JOIN editors e ON e.id = s.updated_by WHERE s.id = ?1",
        params![id],
        |row| {
            let version: u32 = row.get(1)?;
            let published: Option<u32> = row.get(2)?;
            Ok(SongRecord {
                song: from_json(&row.get::<_, String>(0)?)?,
                version,
                published_version: published,
                status: status(version, published),
                updated_by: row.get(3)?,
                updated_at: row.get(4)?,
                review: review.clone(),
            })
        },
    )
    .optional()
}

/// Every song, newest change first.
pub fn list(conn: &Connection) -> rusqlite::Result<Vec<SongSummary>> {
    let mut statement = conn.prepare(
        "SELECT s.id, json_extract(s.data, '$.title'), json_extract(s.data, '$.songbooks[0].entry'),
                s.version, s.published_version, s.updated_at,
                EXISTS (SELECT 1 FROM pending_changes p WHERE p.song_id = s.id AND p.decision IS NULL),
                json_extract(s.data, '$.titleRoman'), e.email,
                COALESCE(json_extract(s.data, '$.license'), 'unknown'),
                TRIM(COALESCE(json_extract(s.data, '$.copyright'), '')) <> ''
         FROM songs s LEFT JOIN editors e ON e.id = s.updated_by
         ORDER BY s.updated_at DESC, s.id",
    )?;
    statement
        .query_map([], |row| {
            let version: u32 = row.get(3)?;
            Ok(SongSummary {
                id: row.get(0)?,
                title: row.get(1)?,
                title_roman: row.get(7)?,
                number: row.get(2)?,
                status: status(version, row.get(4)?),
                version,
                updated_by: row.get(8)?,
                updated_at: row.get(5)?,
                pending: row.get(6)?,
                license: row.get(9)?,
                has_copyright: row.get(10)?,
            })
        })?
        .collect()
}

/// Saves `song` as version `version`, both in `songs` and the history.
/// Its `version` and `updatedAt` fields are set to match.
fn write_version(
    conn: &Connection,
    mut song: Song,
    version: u32,
    editor_id: Option<i64>,
    is_new: bool,
) -> rusqlite::Result<()> {
    let now: String = conn.query_row(&format!("SELECT {NOW}"), [], |row| row.get(0))?;
    song.version = version;
    song.updated_at = now.clone();
    let data = to_json(&song);
    if is_new {
        conn.execute(
            "INSERT INTO songs (id, data, version, updated_by, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)",
            params![song.id, data, version, editor_id, now],
        )?;
    } else {
        conn.execute(
            "UPDATE songs SET data = ?2, version = ?3, updated_by = ?4, updated_at = ?5 WHERE id = ?1",
            params![song.id, data, version, editor_id, now],
        )?;
    }
    conn.execute(
        "INSERT INTO song_versions (song_id, version, data, edited_by, edited_at) VALUES (?1, ?2, ?3, ?4, ?5)",
        params![song.id, version, data, editor_id, now],
    )?;
    Ok(())
}

pub fn create(conn: &Connection, song: Song, editor_id: i64) -> Result<SongRecord, StoreError> {
    let tx = conn.unchecked_transaction()?;
    if get(&tx, &song.id)?.is_some() {
        return Err(StoreError::Exists);
    }
    let id = song.id.clone();
    write_version(&tx, song, 1, Some(editor_id), true)?;
    tx.commit()?;
    get(conn, &id)?.ok_or(StoreError::NotFound)
}

/// One song created by an import: its position in the request, its id
/// (which may have a `-2` added), and its title.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
pub struct ImportedDraft {
    pub index: usize,
    pub id: String,
    pub title: String,
}

/// Creates each song as a new draft, all in one transaction (fast, and
/// all or nothing if the database fails). A taken id gets `-2`, `-3`, ...
pub fn import_drafts(
    conn: &Connection,
    songs: Vec<(usize, Song)>,
    editor_id: i64,
) -> rusqlite::Result<Vec<ImportedDraft>> {
    let tx = conn.unchecked_transaction()?;
    let mut created = Vec::with_capacity(songs.len());
    for (index, mut song) in songs {
        song.id = free_id(&tx, &song.id)?;
        let draft = ImportedDraft {
            index,
            id: song.id.clone(),
            title: song.title.clone(),
        };
        write_version(&tx, song, 1, Some(editor_id), true)?;
        created.push(draft);
    }
    tx.commit()?;
    Ok(created)
}

/// `wanted` if no song has it, else `wanted-2`, `wanted-3`, ... The base
/// is shortened first so the id stays within the 80 letters the rules allow.
fn free_id(conn: &Connection, wanted: &str) -> rusqlite::Result<String> {
    if get(conn, wanted)?.is_none() {
        return Ok(wanted.to_string());
    }
    // Ids are ASCII (s_ + slug), so slicing by bytes is safe here.
    let base = &wanted[..wanted.len().min(2 + 74)];
    let base = base.trim_end_matches('-');
    let mut n = 2;
    loop {
        let candidate = format!("{base}-{n}");
        if get(conn, &candidate)?.is_none() {
            return Ok(candidate);
        }
        n += 1;
    }
}

/// Saves a new version, but only if the song is still at `base_version`:
/// otherwise someone else saved meanwhile, and their work must not be
/// overwritten. The reply then carries their version.
pub fn update(
    conn: &Connection,
    song: Song,
    base_version: u32,
    editor_id: i64,
) -> Result<SongRecord, StoreError> {
    let tx = conn.unchecked_transaction()?;
    let current = get(&tx, &song.id)?.ok_or(StoreError::NotFound)?;
    if current.version != base_version {
        return Err(StoreError::Conflict(Box::new(current)));
    }
    let id = song.id.clone();
    write_version(&tx, song, current.version + 1, Some(editor_id), false)?;
    tx.commit()?;
    get(conn, &id)?.ok_or(StoreError::NotFound)
}

/// What a bulk details change did, or would do on a dry run (task 1d-08).
#[derive(Debug, Default, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DetailsResult {
    /// Songs given a new version, with that version (for publishing next).
    pub changed: Vec<ChangedSong>,
    /// Already had a copyright, and only songs without one were asked for.
    pub kept: Vec<String>,
    /// Already said exactly this.
    pub same: Vec<String>,
    /// Ids that are not in the library (deleted, or a typo).
    pub not_found: Vec<String>,
}

#[derive(Debug, PartialEq, Eq, Serialize)]
pub struct ChangedSong {
    pub id: String,
    pub title: String,
    pub version: u32,
}

/// Applies one details change to many songs, each changed song saved as a
/// new version, all in one transaction: either every song is saved or none.
/// With `dry_run` nothing is written; the result says what would happen.
/// Each changed song is checked by the draft rules first; one that breaks
/// them (a copyright line too long, say) stops the whole change.
pub fn set_details(
    conn: &Connection,
    ids: &[String],
    change: &songs::details::DetailsChange,
    only_missing: bool,
    dry_run: bool,
    editor_id: i64,
) -> Result<DetailsResult, SetDetailsError> {
    use songs::details::{Outcome, apply};
    let tx = conn.unchecked_transaction()?;
    let mut result = DetailsResult::default();
    for id in ids {
        let Some(current) = get(&tx, id)? else {
            result.not_found.push(id.clone());
            continue;
        };
        match apply(&current.song, change, only_missing) {
            Outcome::Kept => result.kept.push(id.clone()),
            Outcome::Same => result.same.push(id.clone()),
            Outcome::Changed(song) => {
                songs::validate(&song, songs::Mode::Draft).map_err(SetDetailsError::Invalid)?;
                let version = current.version + 1;
                result.changed.push(ChangedSong {
                    id: id.clone(),
                    title: song.title.clone(),
                    version,
                });
                if !dry_run {
                    write_version(&tx, *song, version, Some(editor_id), false)?;
                }
            }
        }
    }
    // A dry run drops the transaction without committing, which rolls back.
    if !dry_run {
        tx.commit()?;
    }
    Ok(result)
}

/// Why `set_details` stopped.
#[derive(Debug)]
pub enum SetDetailsError {
    /// A changed song broke the draft rules (e.g. a copyright line too long).
    Invalid(songs::Invalid),
    Sqlite(rusqlite::Error),
}

// `?` on a rusqlite error inside set_details turns it into this type.
impl From<rusqlite::Error> for SetDetailsError {
    fn from(error: rusqlite::Error) -> Self {
        SetDetailsError::Sqlite(error)
    }
}

/// Marks `version` as the live one. It must be the newest version, so an
/// editor only ever publishes what they have seen.
pub fn publish(conn: &Connection, id: &str, version: u32) -> Result<SongRecord, StoreError> {
    let current = get(conn, id)?.ok_or(StoreError::NotFound)?;
    if current.version != version {
        return Err(StoreError::Conflict(Box::new(current)));
    }
    set_published(conn, id, version)?;
    get(conn, id)?.ok_or(StoreError::NotFound)
}

/// Makes `version` the live one. An open approval request for the song is
/// closed as `replaced`: what it asked for is out of date now.
pub fn set_published(conn: &Connection, id: &str, version: u32) -> rusqlite::Result<()> {
    conn.execute(
        &format!("UPDATE songs SET published_version = ?2, published_at = {NOW} WHERE id = ?1"),
        params![id, version],
    )?;
    conn.execute(
        &format!(
            "UPDATE pending_changes SET decision = 'replaced', decided_at = {NOW}
             WHERE song_id = ?1 AND decision IS NULL"
        ),
        params![id],
    )?;
    Ok(())
}

pub fn versions(conn: &Connection, id: &str) -> rusqlite::Result<Vec<VersionInfo>> {
    let mut statement = conn.prepare(
        "SELECT v.version, e.email, v.edited_at, v.version = s.published_version
         FROM song_versions v JOIN songs s ON s.id = v.song_id LEFT JOIN editors e ON e.id = v.edited_by
         WHERE v.song_id = ?1 ORDER BY v.version DESC",
    )?;
    statement
        .query_map(params![id], |row| {
            Ok(VersionInfo {
                version: row.get(0)?,
                edited_by: row.get(1)?,
                edited_at: row.get(2)?,
                published: row.get::<_, Option<bool>>(3)?.unwrap_or(false),
            })
        })?
        .collect()
}

pub fn version_data(conn: &Connection, id: &str, version: u32) -> rusqlite::Result<Option<Song>> {
    conn.query_row(
        "SELECT data FROM song_versions WHERE song_id = ?1 AND version = ?2",
        params![id, version],
        |row| from_json(&row.get::<_, String>(0)?),
    )
    .optional()
}

/// Brings an old version back as a new, unpublished version. History is
/// never rewritten: the versions in between stay, so this can be undone.
pub fn restore(
    conn: &Connection,
    id: &str,
    version: u32,
    editor_id: i64,
) -> Result<SongRecord, StoreError> {
    let tx = conn.unchecked_transaction()?;
    let current = get(&tx, id)?.ok_or(StoreError::NotFound)?;
    let old = version_data(&tx, id, version)?.ok_or(StoreError::NotFound)?;
    write_version(&tx, old, current.version + 1, Some(editor_id), false)?;
    tx.commit()?;
    get(conn, id)?.ok_or(StoreError::NotFound)
}

/// The live version of every published song, for the library files.
pub fn published_songs(conn: &Connection) -> rusqlite::Result<Vec<Song>> {
    let mut statement = conn.prepare(
        "SELECT v.data FROM songs s JOIN song_versions v
         ON v.song_id = s.id AND v.version = s.published_version",
    )?;
    statement
        .query_map([], |row| from_json(&row.get::<_, String>(0)?))?
        .collect()
}

/// Raises the library version by one and returns it with the current time.
pub fn next_library_version(conn: &Connection) -> rusqlite::Result<(u32, String)> {
    conn.query_row(
        &format!(
            "UPDATE server_info SET value = CAST(value AS INTEGER) + 1 WHERE key = 'library_version'
             RETURNING CAST(value AS INTEGER), {NOW}"
        ),
        [],
        |row| Ok((row.get(0)?, row.get(1)?)),
    )
}

/// One-time import of an existing library (server import-library): each
/// song becomes version 1, published. Songs already present are skipped.
/// Returns how many were added.
pub fn import_published(
    conn: &Connection,
    songs: Vec<Song>,
    library_version: u32,
) -> rusqlite::Result<usize> {
    let tx = conn.unchecked_transaction()?;
    let mut added = 0;
    for song in songs {
        if get(&tx, &song.id)?.is_some() {
            continue;
        }
        let id = song.id.clone();
        write_version(&tx, song, 1, None, true)?;
        tx.execute(
            &format!("UPDATE songs SET published_version = 1, published_at = {NOW} WHERE id = ?1"),
            params![id],
        )?;
        added += 1;
    }
    // Continue numbering after the existing library, so apps see the next one as newer.
    tx.execute(
        "UPDATE server_info SET value = MAX(CAST(value AS INTEGER), ?1) WHERE key = 'library_version'",
        params![library_version],
    )?;
    tx.commit()?;
    Ok(added)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;
    use crate::editors::{Role, create_editor};

    // Invented text only (CLAUDE.md hard rule 10).
    fn song(id: &str, line: &str) -> Song {
        songs::normalize(Song {
            id: id.into(),
            title: "नमूना".into(),
            title_roman: None,
            lang: "ne".into(),
            songbooks: vec![],
            authors: vec![],
            copyright: "c".into(),
            license: "permission".into(),
            tags: vec![],
            tune_url: None,
            key: None,
            lyrics: line.into(),
            lyrics_roman: None,
            order: vec![],
            version: 0,
            updated_at: String::new(),
        })
    }

    #[tokio::test]
    async fn create_update_publish_restore() {
        let db = Db::open_in_memory().unwrap();
        db.call(|c| {
            let editor = create_editor(c, "e@example.org", "h", Role::Admin, true)?.id;
            let first = create(c, song("s_a", "पहिलो"), editor).unwrap();
            assert_eq!((first.version, first.status), (1, Status::Draft));
            assert_eq!(first.song.version, 1);
            assert!(matches!(
                create(c, song("s_a", "x"), editor),
                Err(StoreError::Exists)
            ));

            let second = update(c, song("s_a", "दोस्रो"), 1, editor).unwrap();
            assert_eq!(second.version, 2);
            // Based on an old version: refused, with the current one.
            let Err(StoreError::Conflict(current)) = update(c, song("s_a", "तेस्रो"), 1, editor)
            else {
                panic!("expected a conflict");
            };
            assert_eq!(current.version, 2);

            assert!(matches!(publish(c, "s_a", 1), Err(StoreError::Conflict(_))));
            let live = publish(c, "s_a", 2).unwrap();
            assert_eq!(live.status, Status::Published);
            assert_eq!(published_songs(c)?[0].lyrics, "दोस्रो");

            let restored = restore(c, "s_a", 1, editor).unwrap();
            assert_eq!((restored.version, restored.status), (3, Status::Changed));
            assert_eq!(restored.song.lyrics, "पहिलो");
            // The library still has version 2 until the restore is published.
            assert_eq!(published_songs(c)?[0].lyrics, "दोस्रो");

            let history = versions(c, "s_a")?;
            assert_eq!(
                history.iter().map(|v| v.version).collect::<Vec<_>>(),
                [3, 2, 1]
            );
            assert!(history[1].published && !history[0].published);
            assert_eq!(history[0].edited_by.as_deref(), Some("e@example.org"));
            assert_eq!(list(c)?[0].status, Status::Changed);
            Ok(())
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn library_versions_count_up_and_import_continues_them() {
        let db = Db::open_in_memory().unwrap();
        db.call(|c| {
            assert_eq!(
                import_published(c, vec![song("s_x", "क"), song("s_y", "ख")], 7)?,
                2
            );
            assert_eq!(
                import_published(c, vec![song("s_x", "क")], 7)?,
                0,
                "skips existing songs"
            );
            assert_eq!(published_songs(c)?.len(), 2);
            assert_eq!(next_library_version(c)?.0, 8);
            assert_eq!(next_library_version(c)?.0, 9);
            Ok(())
        })
        .await
        .unwrap();
    }
}
