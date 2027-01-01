-- GitLab hosts used to be read as Gitea, which never found the repo (a 404, still recorded as a good check).
-- Rows that exist already would keep that kind: the sync only inserts repos it does not know (seed::insert_repo).
-- Clearing last_ok_at makes the next run a first run, so old tags are stored as baseline and not shown as new.
-- Same hosts as seed::is_gitlab.
UPDATE repos SET kind='gitlab', last_ok_at=NULL, last_error=NULL, unavailable_status=NULL
WHERE kind='gitea' AND (host IN ('gitlab.com', 'gitgud.io') OR host LIKE 'gitlab.%');
