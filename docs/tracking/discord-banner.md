# Discord banner

`server/src/discord.rs` reads the Discord server's name, icon and member counts from Discord's public invite endpoint; `DiscordBanner.svelte` shows them as a compact "Join our Discord" card, the first block on the home page (above the creator credit and hero).

> Read this when: the Discord banner shows the wrong server, no counts, or you change the invite.

## Key files

| Path | What it does |
|---|---|
| `server/src/discord.rs` | `Discord` (`new`, `spawn`, `refresh`, `snapshot`). |
| `server/src/main.rs` | `Discord::new(DISCORD_INVITE or "V3PH3NQwAy")`; spawns refresh every 1800 s when `TRACKER` is not `off`. |
| `server/src/api.rs` | `GET /api/discord` -> `Discord::snapshot()`. |
| `web/src/lib/components/app/DiscordBanner.svelte` | The banner. |
| `web/src/routes/+page.svelte` | Renders `<DiscordBanner />` on the home page. |

## Data source

`GET https://discord.com/api/v10/invites/{code}?with_counts=true`, no token, `User-Agent: actiVIty (https://github.com/exiledddev/activityweb)`, 15 s timeout.

| Stored field | From |
|---|---|
| `name` | `guild.name` |
| `iconUrl` | `https://cdn.discordapp.com/icons/{guild.id}/{guild.icon}.{gif if hash starts with "a_" else png}?size=128`, or null |
| `members` | `approximate_member_count` |
| `online` | `approximate_presence_count` |
| `fetchedAt` | now (kept internally, not returned) |

Non-2xx -> error "Discord answered {status}" logged as a warning; the previous value stays.

## Caching

In memory (`Arc<RwLock<Value>>`), starting as `null`. Refreshed immediately at start, then every 1800 s (hard-coded, not configurable). Nothing in SQLite. With `TRACKER=off` it never refreshes, so name/icon/counts stay null.

## `GET /api/discord`

```json
{ "inviteUrl": "https://discord.gg/V3PH3NQwAy", "name": "...", "iconUrl": "...", "members": 1234, "online": 321 }
```

Before the first successful refresh, all fields except `inviteUrl` are `null`.

## Configuration

| Variable | Default | Meaning |
|---|---|---|
| `DISCORD_INVITE` | `V3PH3NQwAy` | Invite code (not the full URL). |
| `TRACKER` | on | `off` stops the refresh loop. |

## Front end

`DiscordBanner.svelte` starts with `{ inviteUrl: 'https://discord.gg/V3PH3NQwAy', name: null, iconUrl: null, members: null, online: null }`, fetches `/api/discord` on mount and merges the result. It shows:

- the guild icon (falls back to `LogoMark` if missing or the image fails),
- "Join the {name ?? 'actiVIty'} Discord",
- "{members} members · {online} online." only when `members` is truthy,
- a "Join our Discord" button. The whole card links to `inviteUrl`.

The card is kept small: one row from the `phone` breakpoint (760px) up, with a 40px icon, 15px title, 12.5px text and a 32px (`h-8`) button; below that the icon and text share a row and the button goes full width underneath.

A failed fetch is silent; the hard-coded invite still works.

## How to change the invite

1. Set `DISCORD_INVITE` on the server.
2. Update the fallback `inviteUrl` in `DiscordBanner.svelte` so the banner is right even when the API is down.
3. In the static preview the snapshot `data/discord.json` comes from the server at build time (`web/scripts/build-preview.sh`, which runs with `TRACKER=off`, so name/counts are null there).

## Gotchas

- The User-Agent hard-codes a GitHub URL for the project.
- The invite code is duplicated (server default and front-end fallback).
- `DISCORD_INVITE` is not in `server/.env.example`.

## Related

- [README.md](README.md), [x-feed.md](x-feed.md)
- [../backend/config.md](../backend/config.md), [../backend/api.md](../backend/api.md)
- [../frontend/components.md](../frontend/components.md), [../ops/preview-build.md](../ops/preview-build.md)
