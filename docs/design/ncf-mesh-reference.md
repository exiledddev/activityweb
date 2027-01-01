# ncf-mesh reference map

> **Superseded on the Framework5 redesign.** This page describes the older NCF Mesh & Grain system, which the site no longer imports. For the current look read [README.md](README.md) (Framework5). Writing rules and layout lessons here still apply where they don't conflict.

A guided map of the vendored `design/ncf-mesh/` folder: what each file covers, when to open it, and how to search it with the bundled index.

> Read this when: you need the authoritative source for a design rule or value, you want to know which of the 18 knowledge notes or upstream docs answers your question, or you want to query the index (`index/*.json`) instead of reading everything.

## Key files

| Path | What it does |
|---|---|
| `design/ncf-mesh/README.md` | Entry point: what the folder is, the note table, how to search. |
| `design/ncf-mesh/RULES.md` | The contract, rules R-001 to R-086, grouped (look, tokens, colour, mesh, shape, type, interaction, never, writing). |
| `design/ncf-mesh/knowledge/01..18-*.md` | 18 topic notes with YAML front matter (`id`, `title`, `tags`, `related`, `sources`). |
| `design/ncf-mesh/web/` | The drop-in kit (`ncf-tokens.css`, `mesh.css`, `tailwind.css`, `mesh.ts`, `fonts/`). Copied to `web/src/lib/ncf-mesh/`. |
| `design/ncf-mesh/source/` | Verbatim upstream NCF files (MIT): `AGENTS.md`, `CHANGELOG.md`, `LICENSE`, `ncf.toml`, `ncf-app-SKILL.md`, `docs/*`, `docs/reference/*`, `web/ncf-tokens.css`, `brand/*.svg`. |
| `design/ncf-mesh/index/` | Search index: `chunks.json`, `concepts.json`, `graph.json`, `vectors.json`. |
| `design/ncf-mesh/tools/search.mjs` | Node CLI that searches the index (no dependencies, no network). |
| `design/ncf-mesh/tools/build_index.py` | Rebuilds `index/` from the notes and sources. |

**The whole folder is read only.** It is a snapshot of `NativeCompute/NCF@262e7cc` (branch `ncf-mesh`, tag line `v0.5.1-mesh.1`, 2026-12-07). Do not edit it, and do not run `build_index.py` (it rewrites `index/`).

## Order of truth

From `RULES.md`: `source/ncf.toml` (tokens) > `source/docs/reference/MESH-DESIGN-BRIEF.md` + `mesh-concept.html` > the other docs. The knowledge notes restate upstream values; notes 06 (library section), 09 (checkbox), 15, 16 and 18 contain web interpretations, labelled as such. `knowledge/18` loses to everything else if they conflict.

## Where to start for common questions

| Question | Open |
|---|---|
| "Am I allowed to do X?" | `RULES.md`, then `node design/ncf-mesh/tools/search.mjs --rule R-0NN` |
| Which token / utility for a colour | `knowledge/02-colour.md`, then [tokens-and-theming.md](tokens-and-theming.md) |
| Restyling or adding a shadcn-svelte component | `knowledge/16-shadcn-svelte-mapping.md` |
| Tailwind utility vocabulary, forbidden utilities | `knowledge/15-web-kit.md` |
| How this site should apply the rules (honest stats, charts) | `knowledge/18-applying-to-activity.md` |
| Interface copy | `knowledge/12-writing.md` (or upstream `source/docs/writing.md`) |
| Done checklist | `knowledge/14-accessibility-and-qa.md` |
| What it should look like | `source/docs/reference/*.png`, `source/docs/reference/mesh-concept.html` |

## Knowledge notes (`design/ncf-mesh/knowledge/`)

| File | Covers | Read when |
|---|---|---|
| `01-principles.md` | The look in a paragraph, the five rules, where the truth lives, web vs desktop on the `ncf-mesh` branch. | First time in the area. |
| `02-colour.md` | Every colour role with light and dark hex and use: grounds, lines, text, ink accent, selection, status, inverted overlays, tags/groups/avatars, mesh colours, contrast. Notes the `--accent` name clash. | Choosing any colour. |
| `03-mesh-and-grain.md` | Where the mesh may appear; recipes for hero, covers, app mark, empty state, progress bar, selected marker, grain; web performance notes. | Touching any coloured element. |
| `04-typography.md` | Mona Sans and its cuts, the full type scale (size, line, weight, width, tracking), case rules, truncation. | Setting any text style. |
| `05-space-shape-depth.md` | Spacing grid, named layout values, radius scale with element mapping, shadow table, "no glass", focus ring geometry. | Sizing, corners, shadows. |
| `06-motion.md` | Duration tokens, easing, what moves and how, reduced motion, rules for Svelte transitions, Motion and GSAP (interpretation). | Adding any animation. |
| `07-shell-and-layout.md` | Title bar, sidebar, toolbar, stage and page header, inspector, status bar, home grid, responsive collapse. Desktop-app shell; the site uses a website shell instead. | Page structure decisions. |
| `08-components-actions.md` | Buttons (variants, sizes, states), segmented control, dropdowns/menus, tooltips, keycaps, spinner. | Buttons, tabs, menus. |
| `09-components-inputs.md` | Field, search, select, text area, switch, slider, checkbox/radio (interpretation). | Forms. |
| `10-components-display.md` | Tile, stat tile, row, chips, tags, avatar, board, note, update box, progress, empty state, icons, section label, facts list. | Cards, lists, stats. |
| `11-components-overlays.md` | Scrim, dialog, confirmation, settings, command palette, notices (toasts), tray. | Dialogs, palette, toasts. |
| `12-writing.md` | Voice, case, buttons, notices, errors, confirmations, empty states, hints, tooltips, readouts, numbers, "words we use", state in words. | Writing any interface text. |
| `13-brand.md` | NativeCompute name rules, NC logos (theirs, not ours), the mesh app mark, maker line, font and code licences. | Logos, credits, licences. |
| `14-accessibility-and-qa.md` | A11y rules and the seven-step "done" checklist, suggested Playwright/axe automation. | Before handing back UI work. |
| `15-web-kit.md` | The kit files, SvelteKit setup, mode-watcher, Tailwind vocabulary, forbidden utilities, what not to copy from the concept, concept-class cheat sheet. | Wiring styles in `web/`. |
| `16-shadcn-svelte-mapping.md` | Exact class strings for Button, Tabs, menus, Input, Switch, Badge (chip/tag), Card (tile), Dialog, Tooltip, Sonner, Command, Sidebar, Table, Progress, Charts, Skeleton/Avatar/Separator. | Editing `web/src/lib/components/ui/`. |
| `17-icons.md` | Icon style (18px, stroke 1.8, outline, `currentColor`), every concept SVG path with the nearest Lucide name. | Adding an icon. |
| `18-applying-to-activity.md` | Interpretation for this site: screen map (written for a repo-stats site), honest stats, charts, motion budget for a data site. | Any data display. Treat the screen map as outdated (see Gotchas). |

## Upstream sources (`design/ncf-mesh/source/`)

| File | Covers | Read when |
|---|---|---|
| `AGENTS.md` | NCF's agent contract: reading order, tokens-only, components first, Do / Never lists, code rules (Rust-oriented), checks. | You want the original wording of a rule. |
| `ncf-app-SKILL.md` | NCF's skill for building a NativeCompute app: load rules, scaffold, mark, plan screens, build, test, compare with the gallery, ship. Mostly desktop (Rust/egui). | Rarely; for process ideas. |
| `ncf.toml` | The token source of truth (`[color.dark]`, `[color.light]`, sizes, radii, shadows, motion, type rows). | Verifying a token value. |
| `CHANGELOG.md` | NCF release notes; the `0.5.1-mesh.1` entry lists the Mesh tokens and the concept values moved for contrast. | Why a token differs from the concept. |
| `LICENSE` | MIT for NCF. | Licence questions. |
| `docs/design-language.md` | The upstream design-language page: five rules, colour, mesh, type, space, shell, components, motion, icons, dark cast, what not to do, the web. | Original statement of the look. |
| `docs/components.md` | Every NCF component for desktop (`ncf` crate) and the older web (`ncf.css` / `ncf.js`). | Component intent; ignore the `ncf.css` class names (R-078). |
| `docs/recipes.md` | Solved screens: page header, empty state, card grid, confirm before delete, settings tabs, shortcuts, list and detail, maker line, web page head and cards. | Before inventing a new layout. |
| `docs/writing.md` | Upstream writing guide (source of `knowledge/12`). | Copy questions. |
| `docs/motion.md` | Upstream motion guide (source of `knowledge/06`). | Motion questions. |
| `docs/brand.md` | Name, mark, app icons, maker line, logo, fonts. | Brand questions. |
| `docs/app-anatomy.md` | How a desktop NCF app is built on `ncf::app`. | Not relevant to the website. |
| `docs/reference/MESH-DESIGN-BRIEF.md` | The full design brief (641 lines): idea, colour tokens, type, mesh and grain, space/shape/depth, window shell, components, motion, writing, what not to copy, done checks (§11). | Deep detail on any value. |
| `docs/reference/mesh-concept.html` | The interactive HTML concept ("Blackline Mesh", a screenwriting app). Open in a browser; it loads Mona Sans and Courier Prime from Google Fonts. | Seeing exact geometry. Do not copy its content, status dots, blur or window frame (`knowledge/15`). |
| `web/ncf-tokens.css` | Upstream generated tokens (without the `.light`/`.dark` class selectors). | Diffing against the site copy. |
| `brand/*.svg` | NativeCompute's mark, logos and app icon. | Only when crediting NativeCompute. They are not actiVIty's marks. |

## Reference screenshots

All in `design/ncf-mesh/source/docs/reference/`, each in a light and dark version:

| File | Shows |
|---|---|
| `home-light.png`, `home-dark.png` | The concept's home screen: sidebar, search bar, mesh hero with eyebrow/greeting/two buttons, a focus tile with a mesh progress bar, two stat tiles with big numbers, a list with mesh covers, a side tile with avatars. |
| `cards-light.png`, `cards-dark.png` | The concept's Cards view (board of lanes and cards). |
| `components-light.png`, `components-dark.png` | The concept's Components view, the block-by-block component sheet that NCF's desktop gallery "Mesh" page mirrors. |

Use them for side-by-side checks (step 1 of the checklist in `knowledge/14`). They contain things the rules forbid on this site: the "Synced" green dot, "● 2 live" and "● Live" chips, fake people (Sam Reyes, Ben Ito), screenplay content. Copy spacing, radii, weights and colours only.

## The index (`design/ncf-mesh/index/`)

Built by `tools/build_index.py` from `RULES.md`, the knowledge notes, the `web/` kit and the vendored sources. 507 chunks (one per heading section or rule).

| File | Contents | How an agent can use it |
|---|---|---|
| `chunks.json` | `{ meta, chunks: [...] }`. Each chunk: `id` (`doc#heading`, e.g. `rules#never/r-073`, `writing#empty-states`), `doc`, `kind` (`rule` 53, `knowledge` 139, `source` 297, `web` 18), `path`, `title`, `heading`, `anchor`, `text`, `tags`, `concepts`, `rules` cited, `tokens` (CSS variables used), `related_docs`, `sources`, `length`, `similar` (top neighbours with scores). | Pull the exact text for a rule or section without opening files; find every chunk that uses a token (`tokens`) or cites a rule (`rules`). |
| `concepts.json` | 53 concepts (`principles`, `colour`, `mesh`, `button`, `empty-state`, `status-dot`, `honesty`, `charts`, `shadcn`, `accessibility`...) each with `keywords` and the list of chunk ids about it. | Get everything about one topic, e.g. all chunks for `toast`. |
| `graph.json` | `nodes` (types `chunk`, `token`, `concept`, `rule`, `doc`) and `edges` (types `part_of`, `about`, `similar`, `uses_token`, `co_occurs`, `related`, `defines`, `cites`). | Walk relations: which rules define a concept, which chunks use `--signal-soft`, which notes relate. |
| `vectors.json` | `meta` (model `tfidf-sublinear-l2`, `top_terms` 80), `idf` table, `vectors` keyed by chunk id (sparse term to weight maps, L2-normalised). | Cosine similarity for your own queries without an embedding model. |

### Searching

Hybrid BM25 + cosine with concept and tag boosts; no network, no API keys.

```sh
node design/ncf-mesh/tools/search.mjs "primary button hover"
node design/ncf-mesh/tools/search.mjs "dialog footer" --kind knowledge --full
node design/ncf-mesh/tools/search.mjs "empty state" --k 3
node design/ncf-mesh/tools/search.mjs --chunk "mesh#hero-mesh"
node design/ncf-mesh/tools/search.mjs --concept toast
node design/ncf-mesh/tools/search.mjs --rule R-070
node design/ncf-mesh/tools/search.mjs --token --signal-soft
```

Other flags in `search.mjs`: `--tag <tag>`, `--json`. Verified working with Node 22.

Practical pattern for an agent: run a text query, read the top two or three chunk ids, then open the file at the `path#anchor` shown for the full section. For "is this allowed" questions, search with `--kind rule`.

## How to change things

- You do not change this folder. If a rule needs to change for this site, write the site-specific decision in these docs (`docs/design/`) or as a note in the relevant component, and leave `design/ncf-mesh/` untouched.
- If the vendored snapshot is ever refreshed from upstream NCF, then: replace the folder, rerun `python3 design/ncf-mesh/tools/build_index.py`, diff `design/ncf-mesh/web/` against `web/src/lib/ncf-mesh/` and port changes, and update [tokens-and-theming.md](tokens-and-theming.md).

## Gotchas / known inconsistencies

- `knowledge/18-applying-to-activity.md` was written for a GitHub repo statistics site ("Buildwatch rebuild": repos, commits, releases, "Add repo"). The actual site tracks GTA VI PC port builds, their scores and repo activity. The honesty, chart and motion rules apply; the screen map does not match the real routes (`/`, `/builds`, `/builds/[id]`, `/activity`, `/compare`, `/estimate`, `/method`).
- `knowledge/07` describes a desktop-app shell (sidebar, inspector, status bar). The site uses a website shell (top bar with centred nav plus footer, `AppShell.svelte`), described in `web/src/app.css` as "after nativecompute.net's page structure".
- `source/docs/components.md` documents NCF's older web classes (`web/ncf.css`), which this site must not use (R-078). The README's "One thing to know" section explains why.
- `README.md` lists a `cites` edge type in `graph.json`; there is only one such edge, so do not rely on it to find rule citations. Use the `rules` field on chunks instead.
- `MESH-DESIGN-BRIEF.md` mentions `write-*.png` screenshots of a fourth view; they were not vendored.
- The concept HTML and screenshots show forbidden patterns (status dots, blur, fake people). `knowledge/15` "What not to copy" lists them.

## Related

- [README.md](README.md)
- [tokens-and-theming.md](tokens-and-theming.md)
- [ui-patterns.md](ui-patterns.md)
- [../README.md](../README.md)
- [../frontend/README.md](../frontend/README.md)
- [../frontend/routes.md](../frontend/routes.md)
- [../ops/brand-assets.md](../ops/brand-assets.md)
