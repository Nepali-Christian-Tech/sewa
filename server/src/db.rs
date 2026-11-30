//! The SQLite database: opening it, migrations, and running queries from
//! async code.
//!
//! rusqlite is a plain (blocking) library. Axum handlers are async, and a
//! blocking call inside one would stop that thread from serving anyone
//! else. So every query goes through [`Db::call`], which runs it on
//! Tokio's pool of threads meant for blocking work.

use std::path::Path;
use std::sync::{Arc, Mutex};

use rusqlite::Connection;
use thiserror::Error;

/// The migrations, in order. `include_str!` copies each file into the
/// binary at compile time, so the server needs no files next to it.
/// Never edit or reorder one that has shipped; add a new one instead.
const MIGRATIONS: &[(&str, &str)] = &[
    ("0001_init", include_str!("../migrations/0001_init.sql")),
    (
        "0002_editors",
        include_str!("../migrations/0002_editors.sql"),
    ),
    ("0003_songs", include_str!("../migrations/0003_songs.sql")),
    (
        "0004_reports",
        include_str!("../migrations/0004_reports.sql"),
    ),
    (
        "0005_pending",
        include_str!("../migrations/0005_pending.sql"),
    ),
    (
        "0006_shared_lists",
        include_str!("../migrations/0006_shared_lists.sql"),
    ),
];

#[derive(Debug, Error)]
pub enum DbError {
    #[error("database error: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("migration {name} failed: {source}")]
    Migration {
        name: &'static str,
        source: rusqlite::Error,
    },
    #[error(
        "the database is at schema version {found}, newer than this server knows ({known}); run a newer server"
    )]
    TooNew { found: usize, known: usize },
    #[error("the database worker stopped unexpectedly")]
    Worker,
}

/// A shared handle to the database.
///
/// `Arc` lets every request hold the same handle cheaply (a counted
/// reference, not a copy). `Mutex` makes sure only one thread uses the
/// connection at a time, which SQLite needs. One connection is plenty for
/// this app; a pool can replace it later without changing callers.
#[derive(Clone)]
pub struct Db {
    conn: Arc<Mutex<Connection>>,
}

impl Db {
    /// Opens (or creates) the database file and brings it up to date.
    pub fn open(path: &Path) -> Result<Self, DbError> {
        Self::setup(Connection::open(path)?)
    }

    /// An in-memory database, for tests.
    pub fn open_in_memory() -> Result<Self, DbError> {
        Self::setup(Connection::open_in_memory()?)
    }

    fn setup(mut conn: Connection) -> Result<Self, DbError> {
        // WAL lets readers work while a write is in progress. Foreign keys
        // are off by default in SQLite. busy_timeout waits a little instead
        // of failing at once if the file is briefly locked (for example by
        // the nightly backup).
        conn.execute_batch(
            "PRAGMA journal_mode = WAL;
             PRAGMA foreign_keys = ON;
             PRAGMA busy_timeout = 5000;",
        )?;
        migrate(&mut conn)?;
        Ok(Db {
            conn: Arc::new(Mutex::new(conn)),
        })
    }

    /// Runs `f` with the connection on a blocking thread and returns its result.
    ///
    /// `F: FnOnce(&Connection) -> rusqlite::Result<R> + Send + 'static` reads:
    /// "a closure called once, given the connection, that may be moved to
    /// another thread, and borrows nothing that could disappear meanwhile".
    pub async fn call<F, R>(&self, f: F) -> Result<R, DbError>
    where
        F: FnOnce(&Connection) -> rusqlite::Result<R> + Send + 'static,
        R: Send + 'static,
    {
        let conn = Arc::clone(&self.conn);
        tokio::task::spawn_blocking(move || {
            // A poisoned mutex means an earlier query panicked mid-way. The
            // connection itself is still usable, so take it back.
            let guard = conn.lock().unwrap_or_else(|poisoned| poisoned.into_inner());
            f(&guard)
        })
        .await
        .map_err(|_| DbError::Worker)?
        .map_err(DbError::from)
    }
}

/// Applies every migration newer than the database's `user_version`, each
/// in its own transaction: a failed one leaves the database as it was.
fn migrate(conn: &mut Connection) -> Result<(), DbError> {
    let current: usize = conn.query_row("PRAGMA user_version", [], |row| row.get(0))?;
    if current > MIGRATIONS.len() {
        return Err(DbError::TooNew {
            found: current,
            known: MIGRATIONS.len(),
        });
    }
    for (index, (name, sql)) in MIGRATIONS.iter().enumerate().skip(current) {
        let tx = conn.transaction()?;
        tx.execute_batch(sql)
            .map_err(|source| DbError::Migration { name, source })?;
        // PRAGMA does not take ? parameters; the number comes from our own list.
        tx.execute_batch(&format!("PRAGMA user_version = {}", index + 1))?;
        tx.commit()?;
        tracing::info!(migration = name, "applied database migration");
    }
    Ok(())
}

/// The schema version this server expects (one per migration).
pub fn schema_version() -> usize {
    MIGRATIONS.len()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn migrates_a_new_database() {
        let db = Db::open_in_memory().unwrap();
        let (version, created): (usize, String) = db
            .call(|c| {
                let v = c.query_row("PRAGMA user_version", [], |r| r.get(0))?;
                let created = c.query_row(
                    "SELECT value FROM server_info WHERE key = 'created_at'",
                    [],
                    |r| r.get(0),
                )?;
                Ok((v, created))
            })
            .await
            .unwrap();
        assert_eq!(version, schema_version());
        assert!(created.ends_with('Z'), "{created}");
    }

    #[test]
    fn migrating_again_changes_nothing() {
        let dir = std::env::temp_dir().join(format!("webpresent-db-test-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("test.db");
        let _ = std::fs::remove_file(&path);
        drop(Db::open(&path).unwrap());
        // A second open runs no migration twice (the INSERT would fail on a duplicate key).
        drop(Db::open(&path).unwrap());
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn refuses_a_database_from_a_newer_server() {
        let mut conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("PRAGMA user_version = 99").unwrap();
        let err = migrate(&mut conn).unwrap_err();
        assert!(matches!(err, DbError::TooNew { found: 99, .. }), "{err}");
    }
}
