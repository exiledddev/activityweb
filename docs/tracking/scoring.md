# Scoring

The actiVIty score: a weighted mean of five parts, with unmeasured parts dropped, a coverage figure, a confidence level and a label on every part saying where it came from.

> Read this when: you change `server/src/score.rs`, change what the method page says, or need to explain why a build has the score (or no score) it has.

## Key files

| Path | What it does |
|---|---|
| `server/src/score.rs` | `WEIGHTS`, `TARGET_FPS`, `MIN_FRAMES_FOR_PACING`, `REFERENCE_GPU`, `Inputs`, `BenchInput`, `Part`, `Score`, `compute()`, `fmt_int()`, tests. |
| `server/src/api.rs` | `inputs()` builds `Inputs` from a `SnapRow` + `BenchRow`; `summary()`, `ranked()`, `build_detail()` call `score::compute`; `method()` publishes the constants and hard-coded confidence texts; `bench_json()` adds `sample` and `referenceRig`. |
| `web/src/lib/api.ts` | `Score`, `ScorePart`, `Basis`, `Confidence` types. |
| `web/src/lib/format.ts` | `basisLabel()` (measured -> "Measured", rated -> "Tester rating", reported -> "Reported", null -> "Not measured"), `confidenceLabel()`. |
| `web/src/lib/components/app/ScoreBreakdown.svelte`, `Confidence.svelte` | Render `score.parts` and `score.confidence`. |
| `web/src/routes/method/+page.svelte` | "How scoring works" page, fed by `GET /api/method`. |

## Where the inputs come from

`api.rs` `inputs(snapshot, bench)`:

| `Inputs` field | Source |
|---|---|
| `fps`, `stability`, `graphics`, `story` | newest `snapshots` row for the build (`fps` etc. are `REAL`, `NULL` = not measured) |
| `verified` | `snapshots.verified` (1 = tested, 0 = estimated) |
| `bench` | newest `benchmarks` row for the build (`ORDER BY recorded_at DESC, id DESC`): `avg_fps`, `total_frames`, `over50_ms`, `gpu` |

The score is computed on every API request and never stored.

## Constants

```rust
pub const TARGET_FPS: f64 = 30.0;
pub const MIN_FRAMES_FOR_PACING: i64 = 1000;
pub const REFERENCE_GPU: &str = "5050";
```

Since 11 Dec 2026 the inputs come from the fair test: every build runs with the console's own settings (Series S, 1080p output from a 720p render), has its frame-rate cap raised to 60 and its shortcuts switched off; performance is measured against the console's 30 FPS (the user's choice, 11 Dec 2026). Old-test results never count (1 Jan 2027): a build with no fair run (`fair.oldTest` in builds.json) has no score, rank, metrics or FPS tag, only `oldTestScore` and its history, where old-test rows carry `oldTest: true`. `fair.oldTestUntil` marks the imported rows a later fair run replaced, and `fair.oldTestFps` is the FPS it replaced: a row at that same moment with that FPS (the data file was reverted and put back) is an old-test row too. Its fidelity rating may still be the old one (`fair.basis` says so). Builds only testers have run are estimated (a tester's fair FPS scaled to the reference card), are marked not verified and so get low confidence, and have their old default-config benchmark taken off so the estimate is what is scored.

## The five parts

| # | `key` | Label | Weight | Value (0-100, clamped) | `basis` | When `None` (not measured) |
|---|---|---|---|---|---|---|
| 1 | `performance` | Performance | 0.325 | `bench.avg_fps / 30 * 100` if a benchmark with `avg_fps` exists; else `fps / 30 * 100` | `measured` (benchmark) or `reported` (snapshot fps) | no benchmark `avg_fps` and no snapshot `fps` |
| 2 | `pacing` | Frame pacing | 0.125 | `(1 - over50_ms / total_frames) * 100` | `measured` | no benchmark, `total_frames` or `over50_ms` missing, or `total_frames < 1000` |
| 3 | `stability` | Stability | 0.275 | `stability`: the testers' rating; a crash or freeze in the fair runs lowers it | `rated` | `stability` is NULL |
| 4 | `graphics` | Fidelity | 0.275 | `graphics`: 100 less the build's default-config penalties (-10 for rendering 540p where the console renders 720p, -3 for each other unfair default) and the fair test's (settings not held -5 each, switches given back -10 each, dropped draws up to -10, replacement shaders still on -2, the build's own picture switches left on -2 each). Estimated builds start from their old graphics rating. | `rated` | `graphics` is NULL |

Story progress was a fifth part (0.10) until 15 Dec 2026. It is still stored and shown, but no longer scored; its 0.10 went to the four parts above equally (+0.025 each).

Runtime integrity (15 Dec 2026): `fair.integrity` in builds.json holds the 4-gate check (G1 pipelines, G2 ray-tracing geometry, G3 present sync, G4 loops and mesh) as pass / fail / hold. A failed G1 or G2 takes 3 points off fidelity each and, since 17 Dec 2026, a failed G3 or G4 takes 2 points off each (in `metrics.graphics`, listed in `fair.points`); a rejection also shows a red tag on the build page. Before 17 Dec G3 and G4 cost no points. A G1 failure replaces the older dropped-draws and "lets draws go ahead without their pipeline" points.

Console score (1 Jan 2027, `score::compute`): three parts, performance 0.45, stability 0.275, fidelity 0.275. The table above is the formula before it (`compute_before`), still used for history rows without console runs.

- Performance = 1% low 45%, median 27.5%, average 27.5%, each `min(1, fps / 30)`, on an RTX 5070 Ti. Worked out for Series S and for Series X; the score is the average of the two consoles' scores (`score.consoles`).
- The runs are `fair.consoleRuns` in builds.json: `{console: "series-s" | "series-x", gpu, avg, median, low1, version}`, FPS as measured on that card. Put in only checked runs of the newest version, at the console's settings. `seed` keeps them on the snapshot (`snapshots.console_runs`), so each history row is scored from its own runs; several runs on a console count by their median. Every finished Freecam run of that version at the console's settings goes in, whatever processor it ran on: only the card is converted.
- `server/src/cards.rs` converts each run with `card_model.json`, with a number per console. A new card needs no change: it is placed by its name. A console without a run is worked out from the other one. In a hidden-build test the typical error was 9% (Series S) and 7% (Series X), and about 20% for cards without matching runs.
- An update without runs: the same FPS as the row before keeps its runs, another FPS counts as an RTX 5050 Laptop average and is converted.
- Confidence: high = verified and a run on both consoles; medium = a run on at least one; low = the rest.
- The FPS tags come from the same numbers, not from `consoleFps`, once a build has console runs. What the tester bot sends is shown, and only counts once it is in `fair.consoleRuns`.

Gate rules v4 (1 Jan 2027): `fair.integrity.v4` holds a verdict (pass / fail / hold, `g0` also unverified) for G0 to G6 and takes the place of the older gates. The server works the cost out (`server/src/gates.rs`), so `metrics.graphics` and `fair.points` in builds.json keep the older points and are never edited for it: -9 each for G1 and G2, -6 for G4, -6 once for G3 and G5, and G6 at least 6 together with the "Default config" points. Draws that come in late only while shaders compile pass G1. On hold or not checked costs nothing. G0 (provenance) has no points: a fail takes the build off the whole site (the `listed_builds` view), with its rows kept, and it comes back when the verdict changes; `unverified` keeps it listed without a rank.

Details:

- Performance prefers the benchmark. If a benchmark row has `avg_fps`, the snapshot's `fps` is ignored for scoring.
- A benchmark whose `specs.scored` is `false` (`api::scored`) is left out of the score and of the summary's `benchmark` field: a tester's fair run on their own PC (shown as PC 1 for builds scored from it, scaled, via the snapshot's `fps`) or an old-test run (the build's own settings, before 11 Dec 2026). The build page still shows it, with `detail.pcNotScored`; `otherRuns` entries with `oldTest: true` are labelled `detail.pcOldTest`.
- The summary's `benchmark` (compare) is the scored benchmark or, failing that, a tester's fair run (`specs.fair`, `api::fair_run`) with the FPS they sent. The builds list FPS column shows the Series S `consoleFps` tag instead (see below), with "≈". There is no score cap (the 84 cap was removed on 11 Dec 2026).
- `consoleFps` (the FPS tags under a build's name and the builds list FPS column, not scored) is an RTX 5070 Ti figure since 1 Jan 2027 (an RTX 4070 one from 12 Dec 2026): every usable fair run of the build (ours and the testers') converted to an RTX 5070 Ti and averaged (x 2.5 from our RTX 5050 Laptop, from two same-version Freecam pairs at 2.50 and 2.61; x 1.16 RTX 5070, x 0.87 RTX 5090, x 0.94 RTX 5080, x 0.98 RX 9070 XT, x 1.13 RX 7800 XT), one tag per console, `averaged: true` (shown with "=") where it is the average of the build's own runs on that console, `estimated: true` ("≈", dotted) where it is worked out from the other console. Our 8 GB laptop's Series X runs are left out; a console with no usable run is worked out from the other (x or / 0.78). Builds with no fair run get no tag (since 1 Jan 2027). The tags never change a score: the ranking stays on our test PC (tester-only builds' snapshot `fps` is a tester's run x 0.43 RTX 5070 Ti, x 0.38 RTX 5090, x 0.45 RX 9070 XT).
- Performance is capped at 100, so any build averaging 30 FPS or more scores 100 on this part. `benchmarks.target_fps` (often 60 in the data) is not used; the target is always `TARGET_FPS`.
- Every part value is passed through `clamp100` (0..=100).
- Each part also carries a human `note` string, e.g. `"640 of 13,499 frames took longer than 50 ms."` or `"Not measured: the log has 8 frames, fewer than 1,000."`. `fmt_int` adds thousands separators.

### Provenance labels (`Part.basis`)

| `basis` | Meaning | Used for | UI label (`basisLabel`) |
|---|---|---|---|
| `measured` | Read from a benchmark log | performance (from benchmark), pacing | Measured |
| `rated` | A tester's judgement, 0-100 | stability, graphics | Tester rating |
| `reported` | Stated by the tester or developer | performance (snapshot fps), story | Reported |
| `null` | Not measured, left out | any part with no value | Not measured |

## Combining: drop unmeasured parts, renormalise

```rust
sum  = Σ value_i * weight_i   over measured parts (unrounded values)
wsum = Σ weight_i             over measured parts
coverage = round(wsum * 100) / 100          // 2 decimals
value    = if wsum >= 0.5 { Some(round(sum / wsum)) } else { None }
```

- Dividing by `wsum` renormalises: the measured parts share the missing weight in proportion to their own weights.
- If less than half the weight is measured, `value` is `None` (no score). The 0.5 is a literal in `compute()`; `api.rs` `method()` publishes it separately as `minimumCoverage: 0.5`.
- `coverage` is the share of weight measured (0.0 to 1.0).

### Rounding

| What | Rounding |
|---|---|
| `Score.value` | `f64::round` (half away from zero) to an integer, `i64` |
| `Part.value` | 1 decimal: `(v * 10).round() / 10` (display only; the sum uses unrounded values) |
| `Score.coverage` | 2 decimals |
| `ScoreBreakdown.svelte` | shows `Math.round(p.value)%` |

## Confidence

```rust
let pacing_measured = parts[1].value.is_some();
if verified && pacing_measured && coverage >= 0.9 { "high" }
else if verified && coverage >= 0.65             { "medium" }
else                                             { "low" }
```

| Level | Needs |
|---|---|
| `high` | `verified`, pacing measured (benchmark with >= 1,000 frames and `over50_ms`), coverage >= 0.90 |
| `medium` | `verified`, coverage >= 0.65 |
| `low` | everything else (estimated builds always land here) |

Coverage is compared after rounding to 2 decimals. This matters: the float sum of 0.30 + 0.10 + 0.25 + 0.25 can land just under `0.9`, which rounds to `0.9` and passes. If you compare unrounded `wsum`, all-but-story builds would drop to medium.

Confidence is independent of `value`: a build can be `medium` or `low` with a score, and `low` with no score.

## Benchmark comparability and the reference GPU

- `REFERENCE_GPU = "5050"`: the fair test's PC, an NVIDIA RTX 5050 Laptop 8 GB. (Before 11 Dec 2026 it was the BuildWatch 5060 Ti rig, still named in `builds.json` `siteConstants.testRigPrimary`.)
- In `compute()`: if `bench.gpu` is empty/NULL **or** contains `"5050"`, the performance note is `"{fps} FPS average in the benchmark log."`; otherwise the note says it was measured on another card and "is not directly comparable". This only changes the note. The score still uses the FPS.
- In `api.rs` (`bench_json`, `summary`): `referenceRig = gpu.contains("5050")`, and `false` when `gpu` is NULL. The build page uses this flag.
- `bench_json` also adds `sample`: `"full"` if `total_frames >= 1000`, `"small"` if > 0, else `"none"`.
- The match is a case-sensitive substring test.

## Worked example: larpcity (seed data, old formula before 11 Dec 2026)

With today's formula the fair-test larpcity run (19.5 FPS, 2,862 of 5,160 frames over 50 ms, stability 92, fidelity 98) gives 0.30 x 65 + 0.10 x 44.5 + 0.25 x 85 + 0.25 x 85 = 66.45 over 0.9 = **74**. The old example below is kept for the arithmetic.

Inputs (newest snapshot + benchmark from `builds.json`): `fps 28`, `stability 85`, `graphics 90`, `story NULL` ("N/A"), `verified true`; benchmark `avg_fps 28.0`, `total_frames 13499`, `over50_ms 640`, `gpu "NVIDIA RTX 5060 Ti 16GB"`.

| Part | Value | Basis | Weight | value x weight |
|---|---|---|---|---|
| performance | 28.0 / 30 x 100 = 93.333 (shown 93.3) | measured | 0.30 | 28.000 |
| pacing | (1 - 640/13499) x 100 = 95.259 (shown 95.3) | measured | 0.15 | 14.289 |
| stability | 85 | rated | 0.25 | 21.250 |
| graphics | 90 | rated | 0.20 | 18.000 |
| story | not measured | null | (0.10 dropped) | - |

- `sum = 81.539`, `wsum = 0.9` -> `81.539 / 0.9 = 90.60` -> **value 91**.
- `coverage = 0.9`.
- verified, pacing measured, coverage >= 0.9 -> **confidence high**.
- BuildWatch's hand-typed score for the same build was 93 (`reportedScore`).

## Ranking (api.rs `ranked`)

Builds are sorted by: not retired first, then `score.value` descending (no score sorts as -1), then `coverage` descending, then `name` ascending. `rank` (1, 2, ...) is assigned only to non-retired builds with a score.

`scoreDelta` in `summary()`: walking history backwards, the difference between the current derived score and the first earlier snapshot whose derived score differs (or `null` if either is `None`). It stops at the first old-test row: old-test and fair-test scores are not compared.

## Tests in `score.rs`

Run with `cargo test` in `server/`.

| Test | Checks |
|---|---|
| `leaves_out_unmeasured_parts` | fps 15, stability 80, fidelity 90, no story, verified, no bench -> value 72, coverage 0.8, confidence medium. |
| `no_cap_below_100` | fps 30, stability 95, fidelity 100 -> 98: there is no cap below 100. |
| `small_logs_do_not_count_for_pacing` | benchmark with 8 frames -> pacing part `value` is `None`. |
| `too_little_data_gives_no_score` | only stability + story (0.35 weight), not verified -> value `None`, confidence low. |
| `formats_thousands` | `fmt_int(13499) == "13,499"`, `fmt_int(999) == "999"`. |

## How to change the scoring

1. Edit `WEIGHTS` (key, label, weight, `how` text) or the constants in `server/src/score.rs`. The site shows the label and `how` text from `score.parts.<key>` in `web/src/lib/i18n/locales/en.json` (and the confidence texts from `method.confidence`), so update those too ([../frontend/i18n.md](../frontend/i18n.md)). Keep weights summing to 1.0, or coverage stops meaning "share of weight".
2. If you add or reorder parts, `compute()` zips the parts vector with `WEIGHTS` by position, and confidence reads `parts[1]` as pacing. Update both. Also update the `ScorePart.key` union in `web/src/lib/api.ts`.
3. Update the hard-coded texts in `api.rs` `method()` (`confidence.high/medium/low`, `minimumCoverage`). They are not derived from `score.rs`.
4. Update `README.md` ("Five weighted parts (performance 30% ...)").
5. Add or adjust tests in `score.rs`, run `cargo test`.
6. Check `/method` and a build page in the browser. Remember every historical `derivedScore` changes too.

## Method page vs `score.rs`

Checked `web/src/routes/method/+page.svelte` (and the texts `api.rs` `method()` feeds it) against `score.rs`:

| Method page says | Code does | Verdict |
|---|---|---|
| Weights and "how" text per part | Rendered straight from `score::WEIGHTS` | Matches |
| "If a build has no frame-time log, frame pacing is left out and the other four parts share its weight." | Pacing is also left out when the log has fewer than 1,000 frames or no `over50_ms`. | Incomplete, not wrong (the footer line does mention the 1,000-frame minimum) |
| "If less than 50% of the weight is measured, the build gets no score" | `wsum >= 0.5` in `compute()`; 50% comes from `api.rs` `minimumCoverage` literal | Matches, but two separate literals |
| High: "Verified by a tester, frame-time log with at least 1,000 frames, and 90% or more of the weight measured." | Same, using coverage rounded to 2 decimals | Matches |
| Medium: "Verified by a tester and at least 65% of the weight measured." | Same | Matches |
| Low: "Estimated, or too little measured to lean on." | Same | Matches |
| "FPS from any card other than the RTX 5050 Laptop reference rig is marked" | `compute()` treats a benchmark with no GPU recorded as comparable (no mark in the note), while `api.rs` `referenceRig` is `false` for it | Inconsistent between score.rs and api.rs for NULL GPU |
| Labels Measured / Tester rating / Reported / Not measured | `basis` values `measured` / `rated` / `reported` / `null` | Matches |
| "Commits, releases, tags and forks come straight from the GitHub and Gitea APIs. They are shown, never scored." | Never scored: true. Tags are only fetched from GitHub, not Gitea. | Minor mismatch (tracker, not score) |
| "What we dropped: the release-date countdown and the 'playable by' prediction" | The home page shows no ETA countdown; `SinceRelease.svelte` only counts up from the EXE release | Matches |

## Gotchas / known inconsistencies

- **Editor FPS is ignored when a benchmark exists.** Performance uses `bench.avg_fps` if present, and there is no API to add benchmarks, so `POST /api/editor/builds/{id}/snapshots` with a new `fps` does not move performance for benchmarked builds. The `README.md` example (`darner`, `fps: 19.2`) is exactly this case: Darner's score keeps using the benchmark's 17.1.
- **Historical derived scores use today's benchmark.** `build_detail` and `summary` compute every history row with the build's newest benchmark, not the benchmark that existed at that time.
- `fps` from the editor API is not range-checked (stability/graphics/story are checked 0-100); clamping keeps the part in 0-100 anyway.
- `TARGET_FPS = 30` caps performance at 100, so builds above 30 FPS are not separated by performance.
- `benchmarks.target_fps` is stored but unused by scoring.
- `snapshots.status` is not an input to the score.

## Related

- [README.md](README.md), [history-and-events.md](history-and-events.md), [seed-data.md](seed-data.md), [estimator.md](estimator.md)
- [../backend/api.md](../backend/api.md), [../backend/database.md](../backend/database.md)
- [../frontend/routes.md](../frontend/routes.md), [../frontend/components.md](../frontend/components.md)
- [../glossary.md](../glossary.md)
- Presentation (12 Dec 2026, user): our RTX 5050 Laptop runs are shown exactly like testers' runs: every run is titled "<build> · fair run, <date>", run notes do not say which run the score uses, the build page shows one note for every PC and no "reference rig" text, and the method page has no test-rig card. The data side is the scratch pipeline's last step, `neutral.py`. Scores are unchanged by this.
- Bench config and launchers (12 Dec 2026, user): the method page's "The bench config" section (`#bench-config`) lists every setting the fair bench runs with, from `web/src/lib/data/bench-config.json` (the kit's `fair/profiles/series-{s,x}.ini` plus its build switches). Each build's Benchmark tab ends with "Its own launcher vs the bench", the build's `fair.defaultConfig` list: what its own launcher and defaults set differently, read from its source at the tested version (scratch pipeline step `launcher.py`, after `neutral.py`). Text only; points and scores are unchanged.
- 12 Dec 2026 (user): GIMZZY (renamed "GIMZZY (4.7 update)") is scored from its first fair run. The run has no per-frame log, and frame pacing is left out of the score (user) rather than estimated from per-second FPS: the frame counts are taken off its `frameTime`, the other frame-time figures stay as estimates. victory-lowmem keeps its estimate (user). Data step: the scratch pipeline's `update1212.py`, after `launcher.py`.
- 13 Dec 2026 (user): fidelity for clancy-larp was recalculated from scratch: 89 (-3 FSR/DLSS in place of the game's own upscaler, -3 and -2 for its 87 replacement shaders, -3 draws go ahead without their pipeline; its gamma "finding" is the kit comparing the game's step 15 with clancy's 2.40, the same value). Its hand fidelity (92) is gone and it scores 79. Data step: scratch `update1213.py`.
- 24 Dec 2026 (user): tequila v0.5.2, larp-more-better v0.8.1, clancy-larp v2.0.1, mothercore v0.4.0-rc7b and Dagorhir v0.4.1 are scored from their 24 Dec fair runs. For these, crashes in warm-up passes are left out of stability (they are still named in the build's text), and the -3 for DLSS/FSR in place of the game's own upscaler is charged to every one of them; before, only clancy-larp, mothercore, Dagorhir and funk-larp had it. Default-config points go by what the build does on an 8 GB NVIDIA card, its first-start preset included. mothercore's G2 is a fail now: its earlier pass was wrong.
- 25 Dec 2026 (user): RAFx NVIDIA v1.2.5 and PegasusVI v3.2.0 are new; Vertex 3.3.0 and VIcious Cycle (source of 19 Dec) are scored from their 25 Dec fair runs. The -3 for DLSS/FSR in place of the game's own upscaler is charged as on 24 Dec. PegasusVI's five settings that could not be held at the console's values are charged once (-5), not one by one. VIcious Cycle's console values are checked now, so its fidelity no longer comes from the old graphics rating.
- 25 Dec 2026 (user): Shiraz 3.3.0 and VIgilante 3.1.4 are new, and SHADDER v12.0 is scored from its 25 Dec fair run. SHADDER's default-config points go by the preset its own starter picks on an 8 GB card (DLSS quality, 2x frame generation), no longer by the engine's 540p default.
- 29 Dec 2026 (user): Bedrock, Vodka Continued and Nebula are new; Shiraz, LarpRTX, mothercore, tequila, PegasusVI and Coroq are scored again. All nine come from Freecam flights (Meridian 0.4.4: six city zones, 339 s, one warm-up and one measured flight, the console's own settings and ray tracing), not the open-world run with ray tracing at its lowest, so their frame rates are not comparable with the other builds' until those fly too. Such a run has "Freecam flight" in its title; `api.rs` `freecam()` keeps the two scenes apart in frame pacing. Stability is 80 for all nine. Bedrock's G4 is left at "hold": no verdict on its 65,536-round loop limit yet.
- 29 Dec 2026 (user): clancy-larp v3.1.1 is scored from its Freecam flight too (same scene and rules as the nine above). Its render-size points go by the 58% its launcher suggests on desktop 8 GB cards, as for v2.0.1; on slower and laptop cards it suggests half the output size. One earlier flight crashed in the last zone and is not counted.
