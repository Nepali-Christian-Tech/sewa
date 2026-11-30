//! Database backups (task 1b-11).
//!
//! `VACUUM INTO` writes a complete, consistent copy of the database to a
//! new file while the server keeps running (SQLite reads a snapshot, so
//! saves made during the copy are simply not in it). Files are named
//! `webpresent-YYYYMMDD-HHMMSS.mmm.db` in UTC, so sorting by name is
//! sorting by age, and only the newest `keep` are kept.
//!
//! The server makes one when the newest backup is about a day old (checked
//! every hour), so a restart never skips a night or makes an extra copy.
//! `server backup` makes one at once, for before an upgrade.

use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use rusqlite::Connection;
use thiserror::Error;

use crate::db::Db;

const PREFIX: &str = "webpresent-";
const SUFFIX: &str = ".db";
/// A new backup is made when the newest one is older than this.
pub const BACKUP_EVERY: Duration = Duration::from_secs(23 * 60 * 60);
/// How often the server looks.
const CHECK_EVERY: Duration = Duration::from_secs(60 * 60);
/// Older than this, the health check reports the backups as stale.
pub const STALE_AFTER: Duration = Duration::from_secs(48 * 60 * 60);

#[derive(Debug, Error)]
pub enum BackupError {
    #[error("backup folder {0}: {1}")]
    Folder(PathBuf, std::io::Error),
    #[error("backup failed: {0}")]
    Sqlite(#[from] rusqlite::Error),
    #[error("the backup folder path is not valid text")]
    BadPath,
    #[error("{0}")]
    Db(#[from] crate::db::DbError),
}

/// Writes a backup into `dir` (made if missing) and returns its path.
pub fn backup_into(conn: &Connection, dir: &Path) -> Result<PathBuf, BackupError> {
    std::fs::create_dir_all(dir).map_err(|e| BackupError::Folder(dir.to_path_buf(), e))?;
    let stamp: String = conn.query_row("SELECT strftime('%Y%m%d-%H%M%f', 'now')", [], |row| {
        row.get(0)
    })?;
    let mut path = dir.join(format!("{PREFIX}{stamp}{SUFFIX}"));
    // %f above is seconds with milliseconds ("SS.SSS"). VACUUM INTO refuses
    // to overwrite, so two backups in the same millisecond get `~2`, `~3`:
    // `~` sorts after `.`, so the later one still sorts as newer.
    let mut n = 2;
    while path.exists() {
        path = dir.join(format!("{PREFIX}{stamp}~{n}{SUFFIX}"));
        n += 1;
    }
    let text = path.to_str().ok_or(BackupError::BadPath)?;
    conn.execute("VACUUM INTO ?1", [text])?;
    Ok(path)
}

/// Backup files in `dir`, oldest first.
pub fn list(dir: &Path) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
    };
    let mut files: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with(PREFIX) && n.ends_with(SUFFIX))
        })
        .collect();
    files.sort();
    files
}

/// Deletes all but the newest `keep` backups; returns how many went.
pub fn prune(dir: &Path, keep: usize) -> usize {
    let files = list(dir);
    let extra = files.len().saturating_sub(keep);
    files
        .iter()
        .take(extra)
        .filter(|p| std::fs::remove_file(p).is_ok())
        .count()
}

/// How long ago the newest backup was written, if there is one.
pub fn newest_age(dir: &Path) -> Option<Duration> {
    let newest = list(dir).pop()?;
    let modified = std::fs::metadata(newest).ok()?.modified().ok()?;
    Some(
        SystemTime::now()
            .duration_since(modified)
            .unwrap_or_default(),
    )
}

/// One backup now, through the shared connection, then pruning.
pub async fn run(db: &Db, dir: &Path, keep: usize) -> Result<PathBuf, BackupError> {
    let target = dir.to_path_buf();
    // `call` runs the closure on the database's worker thread. Two `?`:
    // the first for the call itself (DbError, turned into BackupError by
    // `#[from]`), the second for the backup's own result.
    let path = db.call(move |c| Ok(backup_into(c, &target))).await??;
    prune(dir, keep);
    Ok(path)
}

/// Runs for as long as the server does: every hour, a backup if the
/// newest one is about a day old. Failures are logged, never fatal: the
/// server goes on serving, and the health check shows the backup as stale.
pub async fn keep_backing_up(db: Db, dir: PathBuf, keep: usize) {
    let mut timer = tokio::time::interval(CHECK_EVERY);
    loop {
        timer.tick().await; // the first tick is immediate
        if newest_age(&dir).is_some_and(|age| age < BACKUP_EVERY) {
            continue;
        }
        match run(&db, &dir, keep).await {
            Ok(path) => tracing::info!(path = %path.display(), "database backup written"),
            Err(error) => tracing::error!(%error, "database backup failed"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn backs_up_and_keeps_the_newest() {
        let dir =
            std::env::temp_dir().join(format!("webpresent-backup-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let conn = Connection::open_in_memory().unwrap();
        conn.execute_batch("CREATE TABLE t (x TEXT); INSERT INTO t VALUES ('sample');")
            .unwrap();

        let first = backup_into(&conn, &dir).unwrap();
        let second = backup_into(&conn, &dir).unwrap();
        assert!(first < second, "names sort by age");
        // The copy is a real database with the data in it.
        let copy = Connection::open(&first).unwrap();
        let x: String = copy.query_row("SELECT x FROM t", [], |r| r.get(0)).unwrap();
        assert_eq!(x, "sample");
        drop(copy);

        // Something else in the folder is never touched.
        std::fs::write(dir.join("notes.txt"), "keep me").unwrap();
        for _ in 0..3 {
            backup_into(&conn, &dir).unwrap();
        }
        assert_eq!(list(&dir).len(), 5);
        assert_eq!(prune(&dir, 2), 3);
        let left = list(&dir);
        assert_eq!(left.len(), 2);
        assert!(!left.contains(&first));
        assert!(dir.join("notes.txt").exists());
        assert!(newest_age(&dir).unwrap() < Duration::from_secs(60));
        std::fs::remove_dir_all(dir).unwrap();
    }
}
