-- 0002: editors, their sessions, and invitations (task 1b-02).
-- Times are ISO 8601 UTC text ('2026-11-30T10:00:00Z'), which sorts and
-- compares correctly as text.

CREATE TABLE editors (
    id            INTEGER PRIMARY KEY,
    -- COLLATE NOCASE: Ram@Example.org and ram@example.org are one account.
    email         TEXT NOT NULL UNIQUE COLLATE NOCASE,
    password_hash TEXT NOT NULL,
    role          TEXT NOT NULL CHECK (role IN ('editor', 'admin')),
    -- A new editor's first changes wait for approval (task 1b-10) until trusted.
    trusted       INTEGER NOT NULL DEFAULT 0 CHECK (trusted IN (0, 1)),
    created_at    TEXT NOT NULL,
    -- Removed editors are disabled, not deleted, so their past edits keep a name.
    disabled_at   TEXT
) STRICT;

-- Only a SHA-256 hash of each session token is stored: a copy of the
-- database cannot be used to log in.
CREATE TABLE sessions (
    token_hash TEXT PRIMARY KEY NOT NULL,
    editor_id  INTEGER NOT NULL REFERENCES editors (id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL
) STRICT;

CREATE INDEX sessions_by_editor ON sessions (editor_id);

CREATE TABLE invites (
    token_hash TEXT PRIMARY KEY NOT NULL,
    email      TEXT NOT NULL COLLATE NOCASE,
    role       TEXT NOT NULL CHECK (role IN ('editor', 'admin')),
    -- NULL for the first admin, made with `server create-admin`.
    created_by INTEGER REFERENCES editors (id),
    created_at TEXT NOT NULL,
    expires_at TEXT NOT NULL,
    used_at    TEXT
) STRICT;
