-- The fair runs a score came from, as JSON: [{console, gpu, avg, median, low1, version}], FPS as measured on that card.
-- server/src/cards.rs converts them to an RTX 5070 Ti. NULL on rows from before 1 Jan 2027, which keep the older score.
ALTER TABLE snapshots ADD COLUMN console_runs TEXT;
