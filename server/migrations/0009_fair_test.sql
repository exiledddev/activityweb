-- The fair test (11 Dec 2026): per build, as JSON text from builds.json (`fair`):
-- {"defaultConfig": ["what the build's own default config does that the console does not", ...],
--  "points": ["each fidelity penalty, and why", ...], "adjustments": ["a part we set by hand, and why", ...],
--  "basis": "where its score's numbers come from"}.
-- Descriptive, kept current by seed::sync like the other build fields. NULL when builds.json has none.
ALTER TABLE builds ADD COLUMN fair TEXT;
