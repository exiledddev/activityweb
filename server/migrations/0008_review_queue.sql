-- Repos under review: one row per Discord review channel named "owner/repo". The Discord bot
-- sends the whole list (PUT /api/editor/review) and the server replaces it, so a channel that
-- is closed or renamed drops off. Unlike snapshots/events this is a live list, not history.
CREATE TABLE review_queue (
    name          TEXT PRIMARY KEY COLLATE NOCASE, -- "owner/repo", lower case as Discord names it
    owner         TEXT NOT NULL,
    repo          TEXT NOT NULL,
    position      INTEGER NOT NULL DEFAULT 0,      -- channel order in the Discord category
    opened_at     TEXT,                            -- when the channel was made, if the bot sent it
    first_seen_at TEXT NOT NULL,                   -- first sync that listed it
    updated_at    TEXT NOT NULL
);

-- When the bot last sent the list (single row, id = 1).
CREATE TABLE review_sync (
    id        INTEGER PRIMARY KEY CHECK (id = 1),
    synced_at TEXT NOT NULL,
    count     INTEGER NOT NULL
);
