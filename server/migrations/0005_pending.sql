-- 0005: changes waiting for an admin (task 1b-10).
--
-- A new (untrusted) editor cannot publish. "Submit for approval" records
-- which saved version they want published; an admin approves it (that
-- version goes live) or rejects it with a note. The song's versions are
-- kept forever in song_versions, so this table only points at one.
-- One open request per song: a new one replaces the old.

CREATE TABLE pending_changes (
    id           INTEGER PRIMARY KEY,
    song_id      TEXT NOT NULL REFERENCES songs (id),
    version      INTEGER NOT NULL,
    submitted_by INTEGER NOT NULL REFERENCES editors (id),
    submitted_at TEXT NOT NULL,
    decision     TEXT,                                -- NULL (open), approved, rejected, replaced
    decided_by   INTEGER REFERENCES editors (id),
    decided_at   TEXT,
    note         TEXT                                 -- the admin's reason, on reject
) STRICT;

CREATE UNIQUE INDEX pending_open ON pending_changes (song_id) WHERE decision IS NULL;
CREATE INDEX pending_by_song ON pending_changes (song_id, id);
