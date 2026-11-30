//! Shared service lists (task 1c-01; docs/DATA_SHAPES.md sections 4 and 8).
//!
//! Anyone can share a list by link, without an account. The server keeps
//! only what a list is made of (typed below, so nothing else can be
//! stored): titles, song ids, Bible references, and display settings.
//! Songs from a device-only library travel as their title alone, never
//! their lyrics (hard rule 4; the shape has no field for lyrics).
//!
//! Ids are random and never listed, so a list is found only by its link.
//! A list nobody has opened for `WEBPRESENT_LIST_EXPIRY_DAYS` is deleted.

use std::time::{Duration, Instant};

use axum::Json;
use axum::extract::{Path, State};
use axum::http::StatusCode;
use rusqlite::{Connection, OptionalExtension, params};
use serde::{Deserialize, Serialize};
use unicode_normalization::UnicodeNormalization;

use crate::api::{ClientIp, ip_key};
use crate::app::AppState;
use crate::db::Db;
use crate::error::ApiError;

const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%SZ', 'now')";
pub const MAX_ITEMS: usize = 200;
const MAX_TEXT: usize = 200;
/// Letters for ids: lower case and digits, without look-alikes (0 o 1 l).
const ID_LETTERS: &[u8] = b"abcdefghijkmnpqrstuvwxyz23456789";
const ID_LENGTH: usize = 10;

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SharedList {
    pub title: String,
    /// YYYY-MM-DD.
    pub date: String,
    pub items: Vec<SharedItem>,
    pub settings: Settings,
}

/// `#[serde(tag = "type")]`: the JSON object's `type` field ("song" or
/// "bible") picks the variant, as in the app's ServiceList.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "camelCase")]
pub enum SharedItem {
    #[serde(rename_all = "camelCase")]
    Song {
        song_id: String,
        /// `public` or `device`.
        library: String,
        /// The title, so the receiver can see what a missing song was.
        title: String,
        order: Option<Vec<String>>,
    },
    Bible {
        #[serde(rename = "ref")]
        reference: Reference,
    },
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Reference {
    pub translation: String,
    pub book: String,
    pub chapter: u32,
    pub verse_start: Option<u32>,
    pub verse_end: Option<u32>,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
    pub background: Background,
    pub lines_per_slide: u32,
    pub verses_per_slide: u32,
    pub show_roman: bool,
    pub show_reference: bool,
    pub text_scale: f64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Background {
    /// `color` or `image` (a built-in background's name).
    #[serde(rename = "type")]
    pub kind: String,
    pub value: String,
}

fn too_long(text: &str, max: usize) -> bool {
    text.chars().count() > max
}

/// A short code: letters, digits, and `-` or `_` only.
fn is_code(text: &str, max: usize) -> bool {
    !text.is_empty()
        && text.len() <= max
        && text
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

impl SharedList {
    /// Checks the limits and puts all text in NFC (hard rule 2).
    /// `self` is taken by value (moved in), changed, and handed back.
    pub fn checked(mut self) -> Result<Self, ApiError> {
        let bad = |what: &str| Err(ApiError::BadRequest(format!("list {what} is not valid")));
        self.title = self.title.trim().nfc().collect();
        if self.title.is_empty() || too_long(&self.title, MAX_TEXT) {
            return bad("title");
        }
        let date_ok = self.date.len() == 10
            && self.date.chars().enumerate().all(|(i, c)| {
                if i == 4 || i == 7 {
                    c == '-'
                } else {
                    c.is_ascii_digit()
                }
            });
        if !date_ok {
            return bad("date");
        }
        if self.items.len() > MAX_ITEMS {
            return Err(ApiError::BadRequest(format!(
                "a shared list has at most {MAX_ITEMS} items"
            )));
        }
        for item in &mut self.items {
            match item {
                SharedItem::Song {
                    song_id,
                    library,
                    title,
                    order,
                } => {
                    *title = title.trim().nfc().collect();
                    let order_ok = order
                        .as_ref()
                        .is_none_or(|o| o.len() <= 50 && o.iter().all(|n| is_code(n, 10)));
                    if !is_code(song_id, 100)
                        || !(library == "public" || library == "device")
                        || too_long(title, MAX_TEXT)
                        || !order_ok
                    {
                        return bad("song item");
                    }
                }
                SharedItem::Bible { reference } => {
                    if !is_code(&reference.translation, 40)
                        || !is_code(&reference.book, 3)
                        || reference.chapter == 0
                        || reference.chapter > 200
                    {
                        return bad("Bible item");
                    }
                }
            }
        }
        let s = &self.settings;
        let settings_ok = (s.background.kind == "color" || s.background.kind == "image")
            && !too_long(&s.background.value, 100)
            && (1..=12).contains(&s.lines_per_slide)
            && (1..=10).contains(&s.verses_per_slide)
            && (0.5..=2.0).contains(&s.text_scale);
        if !settings_ok {
            return bad("settings");
        }
        Ok(self)
    }
}

fn new_id() -> String {
    let mut bytes = [0u8; ID_LENGTH];
    getrandom::fill(&mut bytes).expect("the operating system's random source");
    bytes
        .iter()
        .map(|b| ID_LETTERS[usize::from(*b) % ID_LETTERS.len()] as char)
        .collect()
}

#[derive(Deserialize)]
pub struct CreateBody {
    list: SharedList,
}

#[derive(Serialize)]
pub struct Created {
    id: String,
}

/// `POST /api/lists` `{ list }` → `{ id }` (201). No login; 20 an hour per
/// address (counted with the reports, under its own key).
pub async fn create(
    State(state): State<AppState>,
    ip: ClientIp,
    Json(body): Json<CreateBody>,
) -> Result<(StatusCode, Json<Created>), ApiError> {
    let list = body.list.checked()?;
    let key = format!("list:{}", ip_key(ip.0));
    let now = Instant::now();
    state
        .public_limiter
        .check(&key, now)
        .map_err(|retry_after_secs| ApiError::TooManyAttempts { retry_after_secs })?;
    state.public_limiter.record_failure(&key, now);

    let data = serde_json::to_string(&list).expect("a list always serializes");
    let id = state
        .db
        .call(move |c| {
            // 32^10 ids: a clash is all but impossible, but cheap to rule out.
            loop {
                let id = new_id();
                let inserted = c.execute(
                    &format!(
                        "INSERT OR IGNORE INTO shared_lists (id, data, created_at, last_opened_at)
                         VALUES (?1, ?2, {NOW}, {NOW})"
                    ),
                    params![id, data],
                )?;
                if inserted == 1 {
                    return Ok(id);
                }
            }
        })
        .await?;
    Ok((StatusCode::CREATED, Json(Created { id })))
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Opened {
    list: SharedList,
    created_at: String,
}

/// `GET /api/lists/{id}` → `{ list, createdAt }`. Opening keeps it from expiring.
pub async fn get(
    State(state): State<AppState>,
    Path(id): Path<String>,
) -> Result<Json<Opened>, ApiError> {
    if !is_code(&id, 20) {
        return Err(ApiError::NotFound);
    }
    let found = state.db.call(move |c| open(c, &id)).await?;
    let (data, created_at) = found.ok_or(ApiError::NotFound)?;
    let list: SharedList = serde_json::from_str(&data)
        .map_err(|e| ApiError::Storage(format!("shared list data: {e}")))?;
    Ok(Json(Opened { list, created_at }))
}

fn open(conn: &Connection, id: &str) -> rusqlite::Result<Option<(String, String)>> {
    let found = conn
        .query_row(
            "SELECT data, created_at FROM shared_lists WHERE id = ?1",
            params![id],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    if found.is_some() {
        conn.execute(
            &format!("UPDATE shared_lists SET last_opened_at = {NOW} WHERE id = ?1"),
            params![id],
        )?;
    }
    Ok(found)
}

/// Deletes lists not opened for `days` days; returns how many.
pub fn expire(conn: &Connection, days: u32) -> rusqlite::Result<usize> {
    conn.execute(
        "DELETE FROM shared_lists WHERE last_opened_at < strftime('%Y-%m-%dT%H:%M:%SZ', 'now', ?1)",
        params![format!("-{days} days")],
    )
}

/// Runs for as long as the server does: once an hour, expired lists go.
pub async fn keep_expiring(db: Db, days: u32) {
    let mut timer = tokio::time::interval(Duration::from_secs(60 * 60));
    loop {
        timer.tick().await;
        match db.call(move |c| expire(c, days)).await {
            Ok(0) => {}
            Ok(n) => tracing::info!(deleted = n, "expired shared lists"),
            Err(error) => tracing::error!(%error, "expiring shared lists failed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn unopened_lists_expire() {
        let db = Db::open_in_memory().unwrap();
        db.call(|c| {
            c.execute_batch(
                "INSERT INTO shared_lists VALUES ('old', '{}', '2020-01-01T00:00:00Z', '2020-01-01T00:00:00Z');
                 INSERT INTO shared_lists VALUES ('new', '{}', '2020-01-01T00:00:00Z', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'));",
            )
        })
        .await
        .unwrap();
        assert_eq!(db.call(|c| expire(c, 90)).await.unwrap(), 1);
        let left: Vec<String> = db
            .call(|c| {
                let mut s = c.prepare("SELECT id FROM shared_lists")?;
                let rows = s.query_map([], |r| r.get(0))?;
                rows.collect()
            })
            .await
            .unwrap();
        assert_eq!(left, vec!["new"]);
    }

    #[test]
    fn ids_are_short_and_plain() {
        let id = new_id();
        assert_eq!(id.len(), ID_LENGTH);
        assert!(id.bytes().all(|b| ID_LETTERS.contains(&b)));
        assert_ne!(new_id(), new_id());
    }
}
