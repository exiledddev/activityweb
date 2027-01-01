# Repo tracker

`server/src/tracker.rs` follows each build's source repository on GitHub, GitLab and Gitea/Forgejo hosts, records repo stats over time, turns commits/releases/tags/forks into events, and logs every run.

> Read this when: activity is missing or stale, you hit rate limits, you want to track a new host or repo, or you are changing `tracker.rs`.

## Key files

| Path | What it does |
|---|---|
| `server/src/tracker.rs` | `Tracker` (`new`, `spawn`, `run_once`, `get`, `record_stats`, `insert_events`, `mark_gone`, `github`, `gitea`, `gitlab`). |
| `server/src/seed.rs` | `repo_ref(url)`: decides host, `kind` (`github` / `gitea` / `gitlab` / `untracked`), key and untracked reason. `insert_repo`. |
| `server/src/main.rs` | Reads `GITHUB_TOKEN`, `POLL_SECONDS`, `TRACKER`; starts the loop; handles the `sync` subcommand. |
| `server/src/api.rs` | `sync_state()` (reads `tracker_runs`), `POST /api/editor/sync`, activity endpoints. |
| `server/migrations/0001_init.sql` | `repos`, `repo_stats`, `events`, `http_cache`, `tracker_runs`. |
| `web/src/routes/activity/+page.svelte` | Shows the feed, repo list and "Last sync ..." line. |

## Hosts and repo kinds

`seed::repo_ref` classifies each build URL once, at seed time:

| URL host | `repos.kind` | Tracked? |
|---|---|---|
| `github.com/<owner>/<name>` | `github` | Yes, `Tracker::github` |
| `discord.gg`, `fluxer.gg` | `untracked` | No. Reason: "Shared through an invite link on {host}, which has no public activity feed." |
| `anonymous.4open.science` | `untracked` | No. Reason: "Hosted as an anonymous snapshot, which has no activity feed." |
| `gitlab.com`, `gitgud.io`, `gitlab.*` with `<group>/<name>` (groups can nest) | `gitlab` | Yes, `Tracker::gitlab` (`/api/v4`) |
| any other host with `<owner>/<name>` | `gitea` | Yes, `Tracker::gitea` (assumes Gitea/Forgejo `/api/v1`) |
| any other host without owner/name | `untracked` | No. Reason: "{host} has no repository API we can read." |
| URL not starting with `http` (e.g. Whiplash's `#`) | no `repos` row at all | No |

Repo key: `"{host}/{owner}/{name}"` for tracked kinds (e.g. `git.leonida.now/leonida/mandy`; trailing path such as `/releases` is dropped, `.git` is stripped). For `untracked`, `"{host}/{rest of path}"`.

With the seed data this gives 20 `github` repos (15 current builds + 5 retired), 4 `gitea` repos (`git.gtahub.st/TrustNo1/Darner`, `git.gtahub.st/MrEikka/jaxe`, `git.leonida.now/leonida/mandy`, `oceanport.site/SpaYco/OceanDrive`) and 4 `untracked` (CNF on fluxerusercontent.com, GIMZZY on gofile.io, two retired builds on anonymous.4open.science). Retired builds' repos are tracked too ("development often continues").

## A run: `Tracker::run_once`

1. Insert a `tracker_runs` row with `started_at`.
2. `SELECT ... FROM repos WHERE kind != 'untracked' ORDER BY key`.
3. For each repo: `github(r)` if `kind = 'github'`, `gitlab(r)` if `'gitlab'`, otherwise `gitea(r)`.
   - Success: `UPDATE repos SET last_checked_at=now, last_ok_at=now, last_error=NULL`.
   - Error: `UPDATE repos SET last_checked_at=now, last_error=msg`, push `"{key}: {msg}"` to the run's errors. If the message contains `"rate limit"`, stop the run (remaining repos are skipped).
4. Update the run row: `finished_at`, `repos_checked`, `events_added`, `errors` (JSON array of strings).

## API calls

### GitHub (`Tracker::github`), base `https://api.github.com/repos/{owner}/{name}`

| Call | Used for |
|---|---|
| `GET {base}` | Rename following, `unavailable_status` reset, `record_stats` |
| `GET {base}/commits?per_page=50` | `commit` events |
| `GET {base}/releases?per_page=30` | `release` events (drafts skipped) |
| `GET {base}/tags?per_page=100` | `tag` events (tags that match a release's `tag_name` are skipped) |
| `GET {base}/forks?sort=newest&per_page=30` | `fork` events |

Headers: `Accept: application/vnd.github+json`, `X-GitHub-Api-Version: 2022-11-28`, `Authorization: Bearer $GITHUB_TOKEN` when set. No pagination: only the first page of each list is read.

If the repo call returns 404/451 the method returns early (no other calls). If it returns 304 the other four calls still run (each with its own ETag).

### Gitea / Forgejo (`Tracker::gitea`), base `https://{host}/api/v1/repos/{owner}/{name}`

| Call | Used for |
|---|---|
| `GET {base}` | Must contain `full_name`, else error "{host} does not look like a Gitea or Forgejo server". `record_stats`. |
| `GET {base}/commits?limit=50&stat=false&verification=false&files=false` | `commit` events |
| `GET {base}/releases?limit=30` | `release` events (drafts skipped) |
| `GET {base}/forks?limit=30` | `fork` events |

No tags, no rename following, no token. Errors on the three list calls are ignored (`if let Ok(...)`), unlike GitHub where they fail the repo.

### GitLab (`Tracker::gitlab`), base `https://{host}/api/v4/projects/{owner%2Fname}`

| Call | Used for |
|---|---|
| `GET {base}` | Must contain `path_with_namespace`, else error "{host} does not look like a GitLab server". Rename following, `record_stats` (via `gitlab_stats`). |
| `GET {base}/repository/commits?per_page=50` | `commit` events |
| `GET {base}/releases?per_page=30` | `release` events (`upcoming_release` skipped); the id uses the tag name |
| `GET {base}/repository/tags?per_page=100` | `tag` events (tags with a `release` skipped) |
| `GET {base}/forks?per_page=30` | `fork` events |

No token. Errors on the list calls fail the repo, as for GitHub. GitLab's project call has no watcher count, and no issue count when issues are off.

### Event ids and fields

| `kind` | `events.id` | `actor` | `created_at` |
|---|---|---|---|
| `commit` | `{key}:commit:{sha}` | author login, else commit author name | committer date (else author date; Gitea: `created`) |
| `release` | `{key}:release:{release id}` | author login | `published_at`, else `created_at` |
| `tag` | `{key}:tag:{name}:{sha}` | none | time first seen, with `time_is_estimate = 1` |
| `fork` | `{key}:fork:{fork id}` | fork owner login | fork `created_at` |

Titles: first line of the commit message (body: the rest, max 600 chars), release name (else tag), tag name, fork `full_name`. Inserts are `INSERT OR IGNORE`, so re-seeing an event does nothing; `events_added` counts real inserts. All times go through `seed::to_utc` (RFC 3339, UTC, seconds).

Tags and releases store their tag name in `events.tag`. The feed's `tag` list shows each of a repo's tags once, with or without a release, as the newest event that has it.

`baseline = 1` is set only on tags seen on a repo's first successful run (`last_ok_at IS NULL`). See [history-and-events.md](history-and-events.md).

## HTTP behaviour: ETags, retries, rate limits

`Tracker::get(url, github)`:

- **ETags.** Looks up `http_cache.etag` for the exact URL and sends `If-None-Match`. `304` -> `Fetch::NotModified` (nothing processed). On `200` the new `ETag` (or NULL) is upserted into `http_cache` before the body is used.
- **Gone.** `404` or `451` -> `Fetch::Gone(code)`. For the repo call, `mark_gone` sets `repos.unavailable_status`; the run still counts as OK. A later successful repo call sets it back to NULL.
- **Retries.** Up to 3 attempts on 5xx or network error, sleeping 2 s then 4 s. Client timeout 20 s, `User-Agent: actiVIty-tracker`.
- **Rate limits.** `429`, or `403` with `x-ratelimit-remaining: 0` -> error "hit the GitHub rate limit" (or "host"), which stops the whole run. Other `403`s become "{url} answered 403 Forbidden". `retry-after` / `x-ratelimit-reset` are not read.
- Non-JSON body -> error "{url} did not return JSON".

### Poll interval and budget

| Setting | Default | Notes |
|---|---|---|
| `GITHUB_TOKEN` | unset | Read-only token. Authenticated GitHub limit is 5,000 requests/hour; anonymous is 60/hour. |
| `POLL_SECONDS` | 300 with token, 3600 without | Sleep between runs (after a run finishes). |
| `TRACKER` | on | `off` disables the tracker loop (and the X and Discord loops). |

A GitHub repo costs 5 requests per run (1 if it is gone). With the seed data that is about 100 GitHub requests per run.

## Rename following (GitHub and GitLab)

GitHub redirects renamed/transferred repos and `reqwest` follows the redirect. If the returned `full_name` differs from `owner/name`, the tracker runs `UPDATE repos SET owner=?, name=?, web_url='https://github.com/{full_name}'`. The repo `key` is not changed, so existing events and `repo_stats` stay attached. `builds.repo_url` is not updated.

## Stats over time (`record_stats`)

From the repo call (only when it returns 200):

| `repo_stats` column | GitHub field | Gitea field |
|---|---|---|
| `stars` | `stargazers_count` | `stars_count` |
| `forks` | `forks_count` | `forks_count` |
| `open_issues` | `open_issues_count` (includes PRs on GitHub) | `open_issues_count` |
| `watchers` | `subscribers_count`, else `watchers_count` | `watchers_count` |
| `size_kb` | `size` | `size` |
| `default_branch` | `default_branch` | `default_branch` |
| `pushed_at` | `pushed_at`, else `updated_at` | same |

A row is written only when `(stars, forks, open_issues, watchers, pushed_at)` differs from the newest existing row for that repo. Primary key `(repo_key, observed_at)`, `INSERT OR IGNORE`. The API exposes the newest row in build summaries (`repo.stars`, `repo.forks`, `repo.pushedAt`) and the full series as `repoStats` in `GET /api/builds/{id}`.

## Sync log

`tracker_runs` has one row per run. `api.rs` `sync_state()` returns, in `/api/overview`, `/api/activity` and `/api/method`:

```json
"sync": { "enabled": true, "intervalSeconds": 300,
  "lastRun": { "startedAt": "...", "finishedAt": "...", "reposChecked": 23, "eventsAdded": 4, "errors": [] },
  "trackedRepos": 18, "untrackedRepos": 2, "seededFrom": "Traizeryt/websiteport@ac74f71" }
```

(Numbers shown are what the seed data gives: 23 polled repos including retired builds, 18 tracked and 2 untracked among current builds.)

`lastRun` is the newest run with `finished_at` set. `trackedRepos` / `untrackedRepos` count only repos of non-retired builds. Per-repo state is in `repos.last_checked_at`, `last_ok_at`, `last_error`, `unavailable_status` (shown in `/api/activity` `repos` and on build pages).

## Untrackable sources

Repos with `kind = 'untracked'` are never polled. They keep `untracked_reason`, which the API returns as `repo.untrackedReason` so the UI can say why there is no activity. Builds with no usable URL (Whiplash) have no `repos` row at all.

## Ways to run it

| How | What happens |
|---|---|
| Background loop | `Tracker::spawn(Duration::from_secs(poll_secs))`, started in `main.rs` unless `TRACKER=off`. Runs immediately, then every interval. |
| `cargo run --release -- sync` (or `activity-server sync`) | Migrates, seeds if empty, runs `run_once` once and exits. Works even with `TRACKER=off`. |
| `POST /api/editor/sync` with `Authorization: Bearer $EDITOR_TOKEN` | Spawns `run_once` in the background and returns `{"started": true}` immediately. |

## Common tasks

### Add a repo for an existing build (no API)

```sql
INSERT INTO repos (key, build_id, host, kind, owner, name, web_url)
VALUES ('github.com/owner/name', 'build-id', 'github.com', 'github', 'owner', 'name', 'https://github.com/owner/name');
UPDATE builds SET repo_url='https://github.com/owner/name', repo_host='github.com' WHERE id='build-id';
```

The schema comment says one build has at most one repo, and `api.rs` keys repos by `build_id` (a second row would overwrite the first in `load_world`). On its first run the new repo's tags are stored as baseline.

### Add a new Gitea/Forgejo host

Nothing to do: any unknown host with `/<owner>/<name>` is classified as `gitea`. Check the host answers `GET /api/v1/repos/{owner}/{name}` with a `full_name`.

### Add a self-hosted GitLab

Hosts named `gitlab.*` work already. For another name, add it to `is_gitlab` in `server/src/seed.rs`, and if a database has the repo already, add a migration like `0013_gitlab_repos.sql`.

### Add a different kind of host

1. `server/src/seed.rs` `repo_ref`: add a `match` arm returning the new kind (and add a test in `classifies_hosts`).
2. `server/src/tracker.rs`: add a method like `newhost(&self, r: &RepoRow) -> Result<i64>` using `self.get`, `record_stats` (add a field mapping), `insert_events`, `mark_gone`; add the arm in `run_once` (`_ => self.gitea(r)` catches everything else).
3. Existing rows are not reclassified: update `repos.kind` by SQL for repos already seeded.
4. `web/src/lib/api.ts` `RepoSummary.kind` union, and any UI that switches on kind.
5. `cargo test`, then `cargo run --release -- sync` and check `tracker_runs.errors`.

### Mark a host as untrackable

Add it to the `"discord.gg" | "fluxer.gg"` style arms in `repo_ref` with a reason. For an existing DB, `UPDATE repos SET kind='untracked', untracked_reason='...' WHERE key=...`.

## Gotchas / known inconsistencies

- **Anonymous mode cannot finish a run.** Without `GITHUB_TOKEN`, a run needs about 100 GitHub requests but GitHub allows 60/hour anonymously (unauthenticated 304s still count, per GitHub's docs). The run stops at the rate limit, and since repos are processed in `ORDER BY key` order, the same repos late in the order are starved every hour. Set `GITHUB_TOKEN` in any real deployment.
- `server/.env.example` sets `POLL_SECONDS=300` with an empty `GITHUB_TOKEN`, which overrides the safer 3600 default. Also the binary does not load `.env` files itself (no dotenv crate); variables must come from the environment (e.g. systemd `EnvironmentFile`).
- `oceanport.site/SpaYco/OceanDrive` is classified `gitea` by the catch-all rule. It is probably not a Gitea server, so it likely errors every run ("does not look like a Gitea or Forgejo server" or "did not return JSON") and shows up in `last_error` and run errors.
- **ETag saved before events are stored.** If a GitHub repo fails partway (e.g. rate limit on `/tags`), the events already fetched for that repo are discarded but their ETags were saved, so the next run gets `304` and skips them. They come back only when the list changes (and only if still within the first page).
- A repo's first run marks only tags as `baseline`. Up to 50 commits, 30 releases and 30 forks from before tracking began go into the feed with their real (old) dates.
- No lock between runs: a manual sync during a scheduled run gives two concurrent runs. Inserts are idempotent, but `tracker_runs` gets two overlapping rows.
- The method page says tags come from "the GitHub and Gitea APIs"; Gitea tags are not fetched, so a Gitea repo's Tags list only has the tags of its releases.
- Gitea list-call failures are silent (not in `last_error`).
- `reqwest` `RequestBuilder::header` appends, so GitHub requests carry two `Accept` headers (`application/json` and `application/vnd.github+json`). Harmless so far.

## Related

- [README.md](README.md), [history-and-events.md](history-and-events.md), [seed-data.md](seed-data.md), [scoring.md](scoring.md)
- [../backend/api.md](../backend/api.md), [../backend/database.md](../backend/database.md), [../backend/config.md](../backend/config.md)
- [../ops/deploy.md](../ops/deploy.md), [../ops/local-dev.md](../ops/local-dev.md)
