-- Bundles the tester bot sent to the editor API (server/src/bot_publish.rs), one row per bundle, append-only.
-- `sha256` is the bundle's canonical hash and its Idempotency-Key, so the same bundle sent twice is stored once.
-- The bundle itself is not kept (it holds testers' Discord ids and logs): `shown` is only what build pages show.
-- The newest row per build and kind is the current one. Never read by the score.
CREATE TABLE bot_bundles (
    sha256       TEXT PRIMARY KEY,
    kind         TEXT NOT NULL CHECK (kind IN ('build_entry', 'benchmark', 'integrity')),
    build_id     TEXT NOT NULL REFERENCES builds(id),
    generated_at INTEGER NOT NULL,          -- when the bot made it (unix seconds): an older one than the newest is stale
    received_at  TEXT NOT NULL,
    shown        TEXT NOT NULL DEFAULT 'null'
);
CREATE INDEX bot_bundles_build ON bot_bundles(build_id, kind, generated_at DESC);
