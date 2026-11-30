-- 0003: songs and their history (task 1b-03).
--
-- `songs` holds each song's newest saved copy. Every save also goes into
-- `song_versions`, so any version can be shown or restored. Which version
-- is live in the public library is `published_version` (NULL: never
-- published). A song is a draft (never published), published (the newest
-- version is live), or changed (published, with newer saved edits).

CREATE TABLE songs (
    id                TEXT PRIMARY KEY NOT NULL,
    data              TEXT NOT NULL,                  -- JSON Song (docs/DATA_SHAPES.md section 1)
    version           INTEGER NOT NULL,
    published_version INTEGER,
    updated_by        INTEGER REFERENCES editors (id),
    updated_at        TEXT NOT NULL,
    published_at      TEXT
) STRICT;

CREATE TABLE song_versions (
    song_id   TEXT NOT NULL REFERENCES songs (id),
    version   INTEGER NOT NULL,
    data      TEXT NOT NULL,
    edited_by INTEGER REFERENCES editors (id),        -- NULL for imported songs
    edited_at TEXT NOT NULL,
    PRIMARY KEY (song_id, version)
) STRICT;

-- The version number of the library files (songs/manifest.json). Goes up
-- by one every time the files are rebuilt, so apps download the update.
INSERT INTO server_info (key, value) VALUES ('library_version', '0');
