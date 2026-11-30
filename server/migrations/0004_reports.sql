-- 0004: reports of mistakes and the missing-song log (task 1b-09).
--
-- Anyone may send these, without an account, so they hold no personal
-- data: no address, no name, no device. Sending is rate limited in memory
-- (server/src/reports.rs).

CREATE TABLE reports (
    id           INTEGER PRIMARY KEY,
    song_id      TEXT NOT NULL,                       -- a public song (s_...)
    song_version INTEGER,                             -- the published version the person saw
    note         TEXT NOT NULL,
    created_at   TEXT NOT NULL,
    resolved_at  TEXT,
    resolved_by  INTEGER REFERENCES editors (id)
) STRICT;

CREATE INDEX reports_open ON reports (resolved_at, created_at);

-- One row per search text (normalized), counted. Dismissing hides it
-- until someone asks for it again.
CREATE TABLE missing_searches (
    query         TEXT PRIMARY KEY NOT NULL,
    count         INTEGER NOT NULL,
    first_seen_at TEXT NOT NULL,
    last_seen_at  TEXT NOT NULL,
    dismissed_at  TEXT
) STRICT;
