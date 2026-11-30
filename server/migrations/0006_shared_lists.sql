-- 0006: shared service lists (task 1c-01).
--
-- A list shared by link, made by anyone without an account. `data` is the
-- list as JSON (server/src/lists.rs decides its shape: titles, song ids,
-- Bible references, settings; never lyrics). Lists nobody opens for a
-- while are deleted (WEBPRESENT_LIST_EXPIRY_DAYS).

CREATE TABLE shared_lists (
    id             TEXT PRIMARY KEY NOT NULL,         -- random, 10 letters; never listed
    data           TEXT NOT NULL,
    created_at     TEXT NOT NULL,
    last_opened_at TEXT NOT NULL
) STRICT;

CREATE INDEX shared_lists_last_opened ON shared_lists (last_opened_at);
