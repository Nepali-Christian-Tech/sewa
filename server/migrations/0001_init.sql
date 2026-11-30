-- 0001: the first migration. The real tables arrive with the tasks that
-- use them (editors and sessions in 1b-02, songs in 1b-03). This one only
-- proves the migration path and records when the database was created.

CREATE TABLE server_info (
    key   TEXT PRIMARY KEY NOT NULL,
    value TEXT NOT NULL
) STRICT;

INSERT INTO server_info (key, value) VALUES ('created_at', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'));
