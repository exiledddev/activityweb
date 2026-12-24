-- vodka was taken down (DMCA, 24 Dec 2026) and is withdrawn from the site. Retiring is not enough for that: a retired
-- build keeps its page, badge, history and activity. So its rows leave every table the site reads.
-- They move to `withdrawn_*` tables that no code reads, so a withdrawal can be undone. Drop those to delete for good.

-- Repos ("owner/repo", lower case) that must not come back: /api/review leaves them out and the tester bot cannot add
-- them as a build (server/src/review.rs, server/src/bot_publish.rs).
CREATE TABLE withdrawn_repos (
    name         TEXT PRIMARY KEY COLLATE NOCASE,
    withdrawn_at TEXT NOT NULL
);
INSERT INTO withdrawn_repos VALUES ('skuza/vodka', '2026-12-24'), ('skuza-oss/vodka', '2026-12-24');

CREATE TABLE withdrawn_builds AS SELECT * FROM builds WHERE id = 'vodka';
CREATE TABLE withdrawn_snapshots AS SELECT * FROM snapshots WHERE build_id = 'vodka';
CREATE TABLE withdrawn_benchmarks AS SELECT * FROM benchmarks WHERE build_id = 'vodka';
CREATE TABLE withdrawn_benchmark_retirements AS SELECT * FROM benchmark_retirements
    WHERE benchmark_id IN (SELECT id FROM benchmarks WHERE build_id = 'vodka');
CREATE TABLE withdrawn_images AS SELECT * FROM images WHERE build_id = 'vodka';
CREATE TABLE withdrawn_bot_bundles AS SELECT * FROM bot_bundles WHERE build_id = 'vodka';
-- Its repo, and the one it moved from (kept without a build when the link changed).
CREATE TABLE withdrawn_repo_rows AS SELECT * FROM repos
    WHERE build_id = 'vodka' OR lower(owner || '/' || name) IN (SELECT name FROM withdrawn_repos);
CREATE TABLE withdrawn_repo_stats AS SELECT * FROM repo_stats WHERE repo_key IN (SELECT key FROM withdrawn_repo_rows);
CREATE TABLE withdrawn_events AS SELECT * FROM events WHERE repo_key IN (SELECT key FROM withdrawn_repo_rows);

DELETE FROM benchmark_retirements WHERE benchmark_id IN (SELECT id FROM withdrawn_benchmarks);
DELETE FROM benchmarks WHERE build_id = 'vodka';
DELETE FROM snapshots WHERE build_id = 'vodka';
DELETE FROM images WHERE build_id = 'vodka';
DELETE FROM bot_bundles WHERE build_id = 'vodka';
DELETE FROM events WHERE repo_key IN (SELECT key FROM withdrawn_repo_rows);
DELETE FROM repo_stats WHERE repo_key IN (SELECT key FROM withdrawn_repo_rows);
DELETE FROM repos WHERE key IN (SELECT key FROM withdrawn_repo_rows);
DELETE FROM builds WHERE id = 'vodka';
