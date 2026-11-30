//! Editors, sessions, and invites in SQLite. Plain functions that take a
//! connection; handlers run them through `Db::call`.

use rusqlite::{Connection, OptionalExtension, Row, params};
use serde::{Deserialize, Serialize};

/// SQLite's current time in the format every table uses.
const NOW: &str = "strftime('%Y-%m-%dT%H:%M:%SZ', 'now')";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Editor,
    Admin,
}

impl Role {
    pub fn as_str(self) -> &'static str {
        match self {
            Role::Editor => "editor",
            Role::Admin => "admin",
        }
    }

    fn from_db(text: &str) -> Role {
        // The table's CHECK constraint allows only these two values.
        if text == "admin" {
            Role::Admin
        } else {
            Role::Editor
        }
    }
}

/// An editor as the API shows it. The password hash is never included.
#[derive(Debug, Clone, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Editor {
    pub id: i64,
    pub email: String,
    pub role: Role,
    pub trusted: bool,
    pub created_at: String,
    pub disabled_at: Option<String>,
}

const EDITOR_COLUMNS: &str = "e.id, e.email, e.role, e.trusted, e.created_at, e.disabled_at";

fn editor_from_row(row: &Row) -> rusqlite::Result<Editor> {
    Ok(Editor {
        id: row.get(0)?,
        email: row.get(1)?,
        role: Role::from_db(&row.get::<_, String>(2)?),
        trusted: row.get::<_, i64>(3)? == 1,
        created_at: row.get(4)?,
        disabled_at: row.get(5)?,
    })
}

/// Emails are stored trimmed and in lower case.
pub fn normalize_email(email: &str) -> String {
    email.trim().to_lowercase()
}

/// A light check: something@something.something, no spaces, not absurdly long.
pub fn looks_like_email(email: &str) -> bool {
    let Some((local, domain)) = email.split_once('@') else {
        return false;
    };
    !local.is_empty()
        && domain.contains('.')
        && !domain.starts_with('.')
        && !domain.ends_with('.')
        && !email.contains(char::is_whitespace)
        && email.len() <= 254
}

/// The editor behind a session token hash, if the session is current and
/// the editor is not disabled.
pub fn editor_for_session(conn: &Connection, token_hash: &str) -> rusqlite::Result<Option<Editor>> {
    conn.query_row(
        &format!(
            "SELECT {EDITOR_COLUMNS} FROM sessions s JOIN editors e ON e.id = s.editor_id
             WHERE s.token_hash = ?1 AND s.expires_at > {NOW} AND e.disabled_at IS NULL"
        ),
        params![token_hash],
        editor_from_row,
    )
    .optional()
}

/// An active editor and their password hash, for logging in.
pub fn find_login(conn: &Connection, email: &str) -> rusqlite::Result<Option<(Editor, String)>> {
    conn.query_row(
        &format!(
            "SELECT {EDITOR_COLUMNS}, e.password_hash FROM editors e
             WHERE e.email = ?1 AND e.disabled_at IS NULL"
        ),
        params![email],
        |row| Ok((editor_from_row(row)?, row.get(6)?)),
    )
    .optional()
}

/// Is there an active editor with this email?
pub fn active_email_exists(conn: &Connection, email: &str) -> rusqlite::Result<bool> {
    conn.query_row(
        "SELECT EXISTS (SELECT 1 FROM editors WHERE email = ?1 AND disabled_at IS NULL)",
        params![email],
        |row| row.get(0),
    )
}

pub fn create_editor(
    conn: &Connection,
    email: &str,
    password_hash: &str,
    role: Role,
    trusted: bool,
) -> rusqlite::Result<Editor> {
    conn.execute(
        &format!(
            "INSERT INTO editors (email, password_hash, role, trusted, created_at)
             VALUES (?1, ?2, ?3, ?4, {NOW})"
        ),
        params![email, password_hash, role.as_str(), i64::from(trusted)],
    )?;
    editor_by_id(conn, conn.last_insert_rowid()).map(|e| e.expect("just inserted"))
}

pub fn editor_by_id(conn: &Connection, id: i64) -> rusqlite::Result<Option<Editor>> {
    conn.query_row(
        &format!("SELECT {EDITOR_COLUMNS} FROM editors e WHERE e.id = ?1"),
        params![id],
        editor_from_row,
    )
    .optional()
}

/// Every editor, active ones first, then by email.
pub fn list_editors(conn: &Connection) -> rusqlite::Result<Vec<Editor>> {
    let mut statement = conn.prepare(&format!(
        "SELECT {EDITOR_COLUMNS} FROM editors e ORDER BY e.disabled_at IS NOT NULL, e.email"
    ))?;
    // `query_map` runs the query and turns each row into an Editor; `collect`
    // gathers them, stopping at the first error.
    statement.query_map([], editor_from_row)?.collect()
}

pub fn create_session(
    conn: &Connection,
    editor_id: i64,
    token_hash: &str,
    days: u32,
) -> rusqlite::Result<()> {
    conn.execute(
        &format!(
            "INSERT INTO sessions (token_hash, editor_id, created_at, expires_at)
             VALUES (?1, ?2, {NOW}, strftime('%Y-%m-%dT%H:%M:%SZ', 'now', ?3))"
        ),
        params![token_hash, editor_id, format!("+{days} days")],
    )?;
    // Tidy up: expired sessions are useless.
    conn.execute(
        &format!("DELETE FROM sessions WHERE expires_at <= {NOW}"),
        [],
    )?;
    Ok(())
}

pub fn delete_session(conn: &Connection, token_hash: &str) -> rusqlite::Result<()> {
    conn.execute(
        "DELETE FROM sessions WHERE token_hash = ?1",
        params![token_hash],
    )?;
    Ok(())
}

/// Disables an active editor and ends all their sessions. False when there
/// is no such active editor.
pub fn disable_editor(conn: &Connection, id: i64) -> rusqlite::Result<bool> {
    let tx = conn.unchecked_transaction()?;
    let changed = tx.execute(
        &format!("UPDATE editors SET disabled_at = {NOW} WHERE id = ?1 AND disabled_at IS NULL"),
        params![id],
    )?;
    tx.execute("DELETE FROM sessions WHERE editor_id = ?1", params![id])?;
    tx.commit()?;
    Ok(changed == 1)
}

/// Stores an invite; returns when it expires.
pub fn create_invite(
    conn: &Connection,
    token_hash: &str,
    email: &str,
    role: Role,
    created_by: Option<i64>,
    days: u32,
) -> rusqlite::Result<String> {
    conn.query_row(
        &format!(
            "INSERT INTO invites (token_hash, email, role, created_by, created_at, expires_at)
             VALUES (?1, ?2, ?3, ?4, {NOW}, strftime('%Y-%m-%dT%H:%M:%SZ', 'now', ?5))
             RETURNING expires_at"
        ),
        params![
            token_hash,
            email,
            role.as_str(),
            created_by,
            format!("+{days} days")
        ],
        |row| row.get(0),
    )
}

#[derive(Debug, PartialEq, Eq)]
pub enum AcceptOutcome {
    Accepted(Editor),
    /// Unknown, used, or expired.
    Invalid,
    /// An active editor already has this email.
    EmailTaken,
}

/// Uses an invite: creates the editor (or brings back a disabled one with
/// the new password and role) and marks the invite used, all or nothing.
pub fn accept_invite(
    conn: &Connection,
    token_hash: &str,
    password_hash: &str,
) -> rusqlite::Result<AcceptOutcome> {
    let tx = conn.unchecked_transaction()?;
    let invite: Option<(String, String)> = tx
        .query_row(
            &format!(
                "SELECT email, role FROM invites
                 WHERE token_hash = ?1 AND used_at IS NULL AND expires_at > {NOW}"
            ),
            params![token_hash],
            |row| Ok((row.get(0)?, row.get(1)?)),
        )
        .optional()?;
    let Some((email, role)) = invite else {
        return Ok(AcceptOutcome::Invalid);
    };
    if active_email_exists(&tx, &email)? {
        return Ok(AcceptOutcome::EmailTaken);
    }
    let role = Role::from_db(&role);
    let disabled_id: Option<i64> = tx
        .query_row(
            "SELECT id FROM editors WHERE email = ?1 AND disabled_at IS NOT NULL",
            params![email],
            |row| row.get(0),
        )
        .optional()?;
    let editor = match disabled_id {
        Some(id) => {
            tx.execute(
                "UPDATE editors SET password_hash = ?1, role = ?2, disabled_at = NULL WHERE id = ?3",
                params![password_hash, role.as_str(), id],
            )?;
            editor_by_id(&tx, id)?.expect("exists")
        }
        // New editors start untrusted: their first changes wait for approval (1b-10).
        None => create_editor(&tx, &email, password_hash, role, role == Role::Admin)?,
    };
    tx.execute(
        &format!("UPDATE invites SET used_at = {NOW} WHERE token_hash = ?1"),
        params![token_hash],
    )?;
    tx.commit()?;
    Ok(AcceptOutcome::Accepted(editor))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::db::Db;

    fn conn() -> Db {
        Db::open_in_memory().unwrap()
    }

    #[test]
    fn email_checks() {
        assert_eq!(normalize_email("  Ram@Example.ORG "), "ram@example.org");
        assert!(looks_like_email("ram@example.org"));
        for bad in [
            "ram",
            "ram@",
            "@example.org",
            "ram@example",
            "ram@.org",
            "r am@example.org",
        ] {
            assert!(!looks_like_email(bad), "{bad}");
        }
    }

    #[tokio::test]
    async fn sessions_expire_and_die_with_the_editor() {
        let db = conn();
        db.call(|c| {
            let e = create_editor(c, "a@example.org", "h", Role::Editor, false)?;
            create_session(c, e.id, "live", 30)?;
            // An expired one, written directly.
            c.execute(
                "INSERT INTO sessions VALUES ('old', ?1, '2020-01-01T00:00:00Z', '2020-01-02T00:00:00Z')",
                params![e.id],
            )?;
            assert_eq!(editor_for_session(c, "live")?.map(|x| x.email), Some("a@example.org".into()));
            assert_eq!(editor_for_session(c, "old")?, None);
            assert!(disable_editor(c, e.id)?);
            assert_eq!(editor_for_session(c, "live")?, None);
            assert!(!disable_editor(c, e.id)?, "already disabled");
            Ok(())
        })
        .await
        .unwrap();
    }

    #[tokio::test]
    async fn invites_are_used_once_and_bring_back_disabled_editors() {
        let db = conn();
        db.call(|c| {
            create_invite(c, "t1", "new@example.org", Role::Editor, None, 7)?;
            let AcceptOutcome::Accepted(editor) = accept_invite(c, "t1", "hash1")? else {
                panic!("first use should work");
            };
            assert!(!editor.trusted);
            assert_eq!(accept_invite(c, "t1", "hash2")?, AcceptOutcome::Invalid);
            assert_eq!(accept_invite(c, "nope", "hash2")?, AcceptOutcome::Invalid);

            // Active editor with the email: a second invite cannot take it over.
            create_invite(c, "t2", "NEW@example.org", Role::Admin, None, 7)?;
            assert_eq!(accept_invite(c, "t2", "hash3")?, AcceptOutcome::EmailTaken);

            // Once disabled, a new invite brings the same account back.
            disable_editor(c, editor.id)?;
            create_invite(c, "t3", "new@example.org", Role::Admin, None, 7)?;
            let AcceptOutcome::Accepted(back) = accept_invite(c, "t3", "hash4")? else {
                panic!("re-invite should work");
            };
            assert_eq!(back.id, editor.id);
            assert_eq!(back.role, Role::Admin);
            assert_eq!(back.disabled_at, None);

            // Expired invites do not work.
            c.execute(
                "INSERT INTO invites VALUES ('t4', 'x@example.org', 'editor', NULL, '2020-01-01T00:00:00Z', '2020-01-08T00:00:00Z', NULL)",
                [],
            )?;
            assert_eq!(accept_invite(c, "t4", "h")?, AcceptOutcome::Invalid);
            Ok(())
        })
        .await
        .unwrap();
    }
}
