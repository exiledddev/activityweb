# Hardware estimator

The `/estimate` page ("Will it run on my PC?") projects a build's FPS on the visitor's GPU, CPU, RAM, console profile (Series S / Series X) and ray-tracing choice, from a fixed model file, entirely in the browser. Also covers the home page's "Since EXE was released" timer, which is not the estimator.

> Read this when: you change `web/src/lib/estimator.ts`, the estimate page, or `research/buildwatch/estimator-model.json`, or someone asks how the "prediction" is made.

## Key files

| Path | What it does |
|---|---|
| `research/buildwatch/estimator-model.json` | The model: `gpus`, `cpus`, `buildBaselines`, `consoleProfile`, `measuredFairFps`, plus documentation-only keys. |
| `server/src/api.rs` `estimator()` | `GET /api/estimator`: returns the model file verbatim (`include_str!`, `Content-Type: application/json`). |
| `web/src/lib/estimator.ts` | Types (`Gpu`, `Cpu`, `Baseline`, `Model`, `Factor`, `Estimate`) and `estimate()`. |
| `web/src/routes/estimate/+page.ts` | Loads the model from `/api/estimator`. |
| `web/src/routes/estimate/+page.svelte` | Form (build, GPU, CPU, RAM 8/16/32/64, VRAM 1–64 GB, console profile Series S/X, RT off/on), result card, factor list. |
| `web/src/lib/components/app/SinceRelease.svelte` | Home-page release timer (hard-coded, unrelated to the estimator). |

## Where it runs

All computation is client-side in `estimate()`. The server only serves the JSON. In the static preview build the model is the snapshot `data/estimator.json` (`web/scripts/build-preview.sh`). Since the fair-test rescore (11 Dec 2026) `buildBaselines` has every build on the site (32), so the page lists them all. Defaults: GPU `rtx5050m` (the reference card), CPU `7600x`, RAM 32 GB, Series S, RT off, VRAM = the GPU's `defaultVram`.

## Formula (`estimate(m, buildId, gpu, cpu, ramGb, vramGb, rt, profile)`)

Every baseline is the build's fair-test FPS on our RTX 5050 Laptop (`gpuPerf 0.5`): Series S, the console's own settings, frame-rate cap 60, ray tracing at its lowest. It is the same FPS the site score uses (`basis`: `ours` = our fair run, `tester` = a Discord tester's fair run scaled to our PC, `old` = old FPS x 0.86, used only by this page: those builds have no site score).

| Factor | Value |
|---|---|
| Graphics card | `(gpu.perf / 0.5) ^ 0.42`. `gpuW 0.42` is fitted to the four same-build, same-version pairs of our fair runs and testers' (funk RTX 5070 Ti, larpcity and oceandrive RTX 5090, oceandrive RTX 5080): misses -16%, -6%, +4%, +8% (`_fairFit`). |
| Entry-level card | `entry(gpu.perf) / entry(base.gpuPerf)` with `entry(p) = p < 0.66 ? max(0.54, (p/0.66)^0.78) : 1`. Relative, because the reference card is entry-level itself: a faster card gains the reference's penalty back. |
| Processor, RAM, VRAM, vendor | As before (`ramNeed 16`; `vramNeed` from the fair run's peak VRAM, else 7.5 GB). |
| Console profile | Series S (the baseline): 1. Series X: `seriesXOverS` 0.78 (mean of the testers' 9 same-PC pairs), or `seriesXOverSSmallVram` 0.29 on cards under `smallVramGb` 10 GB (our 8 GB card runs out of video memory on Series X: 0.14-0.52). |
| Ray tracing | On: 0.74 NVIDIA / 0.66 AMD. |

`avg` is clamped to 1..60 (the fair test's cap); there is no soft cap any more. The range is ±25%.

`measured = !rt ? m.measuredFairFps[buildId]?.[profile]?.[gpu.id] ?? null : null`: a fair run on that exact card and console profile (our RTX 5050 Laptop, or a tester's RTX 5070 Ti, 5080, 5090 or RX 9070 XT, Series S or X) is shown as measured. Starting the projection from the nearest measured card instead of the baseline was tried (11 Dec 2026) and dropped: leave-one-out over the 23 measured runs gave a median miss of 15% against 10% for the baseline path.

### Accuracy (11 Dec 2026)

Against all 27 fair runs (ours and testers', both consoles): median miss 9%. On testers' cards, which the baselines are not taken from, within 16% except MiniXS Series X (-25%). Series X on 8 GB cards is the weak spot: our own runs there range from 3 to 10 FPS (oceandrive +103%, larpcity -44%).

### What the page shows

The measured FPS or the projected range, the 1% low, a line saying where the build's baseline comes from (`estimate.basis.*`), and the factors. If the entered VRAM differs from `gpu.defaultVram`, a measured result also says it is for the GPU model and that the VRAM only changes the formula range: `measuredFairFps` is keyed by GPU id and does not tell capacity variants apart.

### VRAM input

Starts at `gpu.defaultVram` and resets to it when the GPU changes. Accepts whole GB from 1 to 64; it is rounded and clamped when it loses focus, and an empty field returns to the default. The value goes to `estimate()` as `vramGb`, where it drives the VRAM shortfall factor and, below `smallVramGb` (10 GB), which Series X ratio is used.

## The model file

See [seed-data.md](seed-data.md) for the full schema. In short:

| Key | Type | Used by `estimator.ts` |
|---|---|---|
| `gpus` | 43 x `{id, name, vendor ('nvidia'/'amd'), perf, defaultVram}`; `perf` relative to RTX 5060 Ti = 1.0 | yes; `defaultVram` seeds the VRAM field |
| `cpus` | 57 x `{id, name, group, perf}` | yes |
| `buildBaselines` | 15 x `{avg, low, peak, gpuPerf, cpuPerf, cpuW, gpuW, vramNeed, ramNeed, amdPenalty, nvPenalty, baseStab}` keyed by build id | yes (`peak`, `cpuW`, `baseStab` are not used) |
| `consoleProfile` | `{baseline: 'series-s', seriesXOverS: 0.78, smallVramGb: 10, seriesXOverSSmallVram: 0.29, _basis}` | yes |
| `measuredFairFps` | `{buildId: {'series-s'/'series-x': {gpuId: fps}}}`: fair runs (RT lowest) on an exact card, 10 builds; runs on older versions, broken-looking runs and passes on the build's own settings are left out (see gen notes) | yes, exact GPU and profile match only |
| `_about`, `_dec9Basis`, `fallbackBaseline`, `formula` | strings / object of strings describing BuildWatch's original estimator | no (documentation) |

## Differences from BuildWatch's original estimator (`formula` in the model)

actiVIty kept the core multiplication but dropped or simplified parts:

- Measured path: BuildWatch interpolated measured FPS by GPU perf within a vendor and extrapolated; actiVIty only uses an exact GPU id match and shows it as is.
- 1% low: original also multiplied by `cpuFactor^0.45` and `0.88` for sub-4060 cards; actiVIty does not.
- Dropped outputs: `peak`, `low01`, `medianFrameMs`, `stability`, `verdict`, `bottleneck`, `stutterRisk`.
- Dropped `fallbackBaseline`: builds without a baseline cannot be estimated.
- Dropped the fake "AI analysis" progress messages (`uiTheatre`).
- Added the ±25% range and the per-factor explanations.

## How to update the model

1. Edit `research/buildwatch/estimator-model.json` (add a GPU/CPU, a baseline keyed by the build's `builds.id`, or a fair-run FPS in `measuredFairFps` keyed by build id, console profile, then GPU id). After a rescore, baselines should match the FPS the build's score uses.
2. Keep `gpu.vendor` to `nvidia` or `amd` (the TS type also allows `intel`; RT then uses the 0.74 multiplier).
3. Rebuild and restart the server: the file is compiled in with `include_str!`, so a running server keeps the old model.
4. If you change the shape, update the interfaces in `web/src/lib/estimator.ts`.
5. Open `/estimate`, pick the build, and check the factor list.

## Release timer (not the estimator)

`SinceRelease.svelte` on the home page shows one hard-coded timer, "Since EXE was released", counting up from `2026-11-23T14:36:00Z`. It is not computed from scores. The "Playable ETA" countdown that used to sit beside it was removed; `builds.json` still carries the old BuildWatch constants (`siteConstants.exeReleasedAt`, `playableEtaTarget`, `playablePredictionLabel`), which nothing reads.

## Gotchas / known inconsistencies

- `cpuW` exists in every baseline but the CPU factor ignores it; `gpuW` is used.
- The "Vendor support" text says "tuned for AMD" or "tuned for NVIDIA" based only on whether `nvPenalty < 1`.
- Baselines with `basis: 'old'` are old FPS x 0.86 on mixed rigs, not fair runs; the page says so under the result.
- The tester scaling in the site scores (x 0.43 RTX 5070 Ti, x 0.38 RTX 5090, x 0.45 RX 9070 XT) is measured per card, while the estimator uses the fitted `gpuW 0.42`; they differ by up to about 15%. Since 1 Jan 2027 the FPS tags (not scored) convert every fair run to an RTX 5070 Ti with measured factors (x 2.5 from our laptop), where the estimator's curve gives x 1.97: the estimator reads lower than the tags for laptop-tested builds.
- `_about` says "Purely client-side heuristic; no server." That still holds for computation; the server only serves the file.

## Related

- [README.md](README.md), [seed-data.md](seed-data.md), [scoring.md](scoring.md)
- [../frontend/routes.md](../frontend/routes.md), [../frontend/components.md](../frontend/components.md)
- [../backend/api.md](../backend/api.md)
