-- mothercore's repo was transferred from motherforge to ScikuVRC on GitHub. It is the same repo, so its row, numbers and
-- events move to the new name, ids and links included: nothing is listed twice and its history stays with the build.
INSERT INTO repos (key,build_id,host,kind,owner,name,web_url,untracked_reason,last_checked_at,last_ok_at,last_error,unavailable_status)
    SELECT 'github.com/ScikuVRC/mothercore', build_id, host, kind, 'ScikuVRC', name, 'https://github.com/ScikuVRC/mothercore',
        untracked_reason, last_checked_at, last_ok_at, last_error, unavailable_status
    FROM repos WHERE key='github.com/motherforge/mothercore';
UPDATE repo_stats SET repo_key='github.com/ScikuVRC/mothercore' WHERE repo_key='github.com/motherforge/mothercore';
UPDATE events SET repo_key='github.com/ScikuVRC/mothercore',
    id=replace(id, 'github.com/motherforge/mothercore:', 'github.com/ScikuVRC/mothercore:'),
    url=replace(url, 'https://github.com/motherforge/mothercore/', 'https://github.com/ScikuVRC/mothercore/')
    WHERE repo_key='github.com/motherforge/mothercore';
DELETE FROM repos WHERE key='github.com/motherforge/mothercore';
