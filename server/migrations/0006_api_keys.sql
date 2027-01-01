-- Keys for the public data API (/api/v1). Only the SHA-256 of a key is stored; the key itself
-- is shown once, when it is created. Revoking sets revoked_at; rows are never deleted.
CREATE TABLE api_keys (
    id           INTEGER PRIMARY KEY AUTOINCREMENT,
    name         TEXT NOT NULL,            -- who the key was given to
    scope        TEXT NOT NULL DEFAULT 'data' CHECK (scope IN ('data', 'embed')), -- embed keys only load /api/v1/embed/*
    prefix       TEXT NOT NULL,            -- first characters of the key, to tell keys apart
    key_hash     TEXT NOT NULL UNIQUE,     -- hex SHA-256 of the full key
    created_at   TEXT NOT NULL,
    revoked_at   TEXT,
    last_used_at TEXT,
    uses         INTEGER NOT NULL DEFAULT 0  -- counted in memory, written about once a minute
);
