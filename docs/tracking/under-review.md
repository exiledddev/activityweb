# Under review

Repos that are being checked before they become builds: no score, rank, benchmarks or links yet. Shown on `/review` and in a card on the home page under the race.

## Where the list comes from

The project's Discord has a category of review channels, one per repo, named `owner/repo` (for example `jrjy3/revive`). A Discord bot that runs on the same server reads that category and sends the whole list of matching channel names to the site. The site never talks to Discord for this.

- The bot always sends the **full** list. The server replaces what it had: names not in the new list are deleted, so a closed, moved or renamed channel drops off at the next sync. Sending an empty list clears it.
- Repos the site already shows as builds are hidden from `/api/review` (and so from `/review` and the home card), because some review tickets stay open after a build is added. Match is `owner/repo`, case-insensitive, against every `repos` row (`owner`, `name`) and every `builds.repo_url`, retired builds included (`review::shown_repos`). The row stays in `review_queue`; it is only left out of the answer.
- Order is the order the bot sends (channel position in the category).
- This is a live list, not history: unlike `snapshots`/`events`, its rows are updated and deleted.

## Key files

| Path | What it does |
|---|---|
| `server/migrations/0008_review_queue.sql` | Tables `review_queue` (one row per repo) and `review_sync` (time and size of the last sync). |
| `server/src/review.rs` | `list` (GET `/api/review`), `replace` (PUT `/api/editor/review`), `parse_name` (the name check). |
| `web/src/routes/review/+page.{ts,svelte}` | The `/review` page. |
| `web/src/routes/+page.{ts,svelte}` | Home loads `/api/review` and shows up to 6 repos when the list is not empty. |
| `web/src/lib/components/app/ReviewRow.svelte` | One repo card: avatar, repo, owner, "added ..." and an "In review" tag. |

## Contract

`PUT /api/editor/review`, JSON body, header `Authorization: Bearer <token>` where the token is `REVIEW_TOKEN` (or `EDITOR_TOKEN`). With neither set the route answers 403. nginx only passes GET/HEAD from the internet, so the bot calls the server on its local address.

```json
{ "repos": ["jrjy3/revive", "iceboerg00/larp-amd"] }
```

or, with the channel's creation time (shown as "added ..."; otherwise the time the site first saw it):

```json
{ "repos": [{ "name": "jrjy3/revive", "openedAt": "2026-12-01T10:00:00Z" }] }
```

Answer: `{ count, added, removed, skipped: string[], syncedAt }`. At most 500 entries.

`parse_name` accepts `owner/repo`, lower-cased and trimmed (a look-alike slash, U+2215, U+2044 or U+FF0F, counts as `/`): owner 1-39 characters of `a-z 0-9 - _ .` starting with a letter or digit; repo 1-100 characters of `a-z 0-9 - _ .`. Anything else (for example `general` or `ticket-12`) is listed in `skipped` and left out. Duplicates are kept once.

`GET /api/review` (public): `{ repos: { name, owner, repo, position, openedAt, firstSeenAt }[], syncedAt: string|null }`.

## Avatars

`ReviewRow` asks for the owner's GitHub avatar; `Cover` falls back to the letter tile when it fails (owner not on GitHub, or the name differs in case).
