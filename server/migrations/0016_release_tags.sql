-- The tag of a tag or release, so the Tags list can show both. Without it the list only had tags with no release.
-- Older rows get it from their link: .../releases/tag/<tag> (GitHub, Gitea) or .../-/releases/<tag> (GitLab).
ALTER TABLE events ADD COLUMN tag TEXT;
UPDATE events SET tag = CASE
    WHEN instr(url, '/releases/tag/') > 0 THEN substr(url, instr(url, '/releases/tag/') + 14)
    WHEN instr(url, '/-/releases/') > 0 THEN substr(url, instr(url, '/-/releases/') + 12)
END WHERE kind = 'release';
UPDATE events SET tag = replace(replace(replace(replace(tag, '%2F', '/'), '%2B', '+'), '%23', '#'), '%25', '%') WHERE tag LIKE '%\%%' ESCAPE '\';
UPDATE events SET tag = title WHERE kind = 'tag';
CREATE INDEX events_tag ON events(repo_key, tag) WHERE tag IS NOT NULL;
