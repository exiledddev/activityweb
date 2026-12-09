# Hardware estimator

The `/estimate` page ("Will it run on my PC?") projects a build's FPS on the visitor's GPU, CPU, RAM and ray-tracing choice, from a fixed model file, entirely in the browser. Also covers the home page's "Since EXE was released" timer, which is not the estimator.

> Read this when: you change `web/src/lib/estimator.ts`, the estimate page, or `research/buildwatch/estimator-model.json`, or someone asks how the "prediction" is made.

## Key files

| Path | What it does |
|---|---|
| `research/buildwatch/estimator-model.json` | The model: `gpus`, `cpus`, `buildBaselines`, `measuredRtOffMedianFpsByGpu`, plus documentation-only keys. |
| `server/src/api.rs` `estimator()` | `GET /api/estimator`: returns the model file verbatim (`include_str!`, `Content-Type: application/json`). |
| `web/src/lib/estimator.ts` | Types (`Gpu`, `Cpu`, `Baseline`, `Model`, `Factor`, `Estimate`) and `estimate()`. |
| `web/src/routes/estimate/+page.ts` | Loads the model from `/api/estimator`. |
| `web/src/routes/estimate/+page.svelte` | Form (build, GPU, CPU, RAM 8/16/32/64, VRAM 1–64 GB, RT off/on), result card, factor list. |
| `web/src/lib/components/app/SinceRelease.svelte` | Home-page release timer (hard-coded, unrelated to the estimator). |

## Where it runs

All computation is client-side in `estimate()`. The server only serves the JSON. In the static preview build the model is the snapshot `data/estimator.json` (`web/scripts/build-preview.sh`). The page lists only builds from `/api/overview` whose `id` has an entry in `buildBaselines` (9 today: `cnf`, `darner`, `foxhound`, `jaxe`, `revictory`, `mandy`, `vesper`, `victory-xmem`, `leila`). Defaults: GPU `rtx4060`, CPU `7600x`, RAM 32 GB, RT off, and VRAM set to the selected GPU's `defaultVram`. The VRAM field can be changed to any whole-GB value from 1 to 64; changing the GPU resets it to that GPU's catalog default.

## Formula (`estimate(m, buildId, gpu, cpu, ramGb, vramGb, rt)`)

Returns `null` if the build has no baseline. `base = m.buildBaselines[buildId]`.

| Factor (label) | Value | Shown when |
|---|---|---|
| Graphics card | `gpuF = (gpu.perf / base.gpuPerf) ^ base.gpuW` | always |
| Entry-level card | `sub = gpu.perf < 0.66 ? max(0.54, (gpu.perf / 0.66) ^ 0.78) : 1` (0.66 = RTX 4060) | `sub < 1` |
| Processor | `cpu.perf < 0.85 ? max(0.56, (cpu.perf / 0.85) ^ 0.72) : min(1.08, (cpu.perf / base.cpuPerf) ^ 0.22)` | always |
| System memory | `ram <= 8: 0.58`; `< 16: 0.75`; `< base.ramNeed: max(0.84, 1 - (ramNeed - ram) * 0.01)`; else 1 | `< 1` |
| Video memory | `short = max(0, base.vramNeed - vramGb)`; `short > 0 ? max(0.52, 1 - short * 0.052) : 1` | `< 1` |
| Vendor support | `gpu.vendor === 'amd' ? base.amdPenalty : base.nvPenalty` | `!= 1` |
| Ray tracing | RT on: 0.66 AMD, 0.74 otherwise | RT on |

```ts
avg = base.avg * gpuF * sub * cpuF * ramF * vramF * vendorF * rtF;
if (avg > 26) avg = 26 + 9 * (1 - Math.exp(-(avg - 26) / 9));   // soft cap
avg = clamp(avg, 1, 35);
onePercent = max(0.4, min(avg * 0.72, avg * (base.low / base.avg) * ramF));
low  = avg * 0.75;  high = avg * 1.25;                           // the ±25% range
measured = !rt ? m.measuredRtOffMedianFpsByGpu[buildId]?.[gpu.id] ?? null : null;
kind = measured !== null ? 'measured' : 'projected';
```

All outputs are rounded to 1 decimal. `vramShortGb` is returned too.

### What the page shows

- `kind === 'measured'`: the tester-measured median FPS associated with that GPU id (RT off), labelled "Imported from old bench reports", plus "The formula below would have guessed {low}-{high} FPS."
- If the entered VRAM differs from `gpu.defaultVram`, the measured result also says that the tester number is for the GPU model and that the selected VRAM only changes the formula range. The measurement table is keyed by GPU id and does not distinguish capacity variants.
- `kind === 'projected'`: "{low}-{high} FPS" and "1% lows near {onePercent}".
- A bar of the middle figure against 30 FPS, and the factor list with each `value` and `why`.

### VRAM input

The form starts from `gpu.defaultVram`, then passes the selected capacity to `estimate()` as `vramGb`. The input accepts whole GB from 1 through 64, is clamped and rounded when it loses focus, and resets to the catalog default when the GPU changes. An empty field returns to that default. The existing VRAM penalty formula is unchanged: it compares the selected capacity with `base.vramNeed`, applies the current shortfall factor to the projected range, and does not alter a tester-reported median. `defaultVram` remains the fallback and initial value; it is not a claim that every card of that model has the same capacity.

### Example

Darner on an RTX 3060 (`perf 0.56`, 12 GB), Ryzen 5 7600X (`perf 0.96`), 32 GB, RT off. Baseline `avg 18.0, gpuPerf 1.0, gpuW 0.55, cpuPerf 1.0, vramNeed 11.1, ramNeed 24`.

- Graphics card `0.56^0.55 = 0.727`, Entry-level `(0.56/0.66)^0.78 = 0.880`, Processor `min(1.08, 0.96^0.22) = 0.991`, RAM 1, VRAM 1, vendor 1.
- `avg = 18.0 x 0.727 x 0.880 x 0.991 = 11.4`, range 8.6-14.3, 1% low about 5.7.
- `measuredRtOffMedianFpsByGpu.darner.rtx3060 = 15.0` exists, so the page shows **15 FPS, measured**, and notes the formula would have said 8.6-14.3.

## The model file

See [seed-data.md](seed-data.md) for the full schema. In short:

| Key | Type | Used by `estimator.ts` |
|---|---|---|
| `gpus` | 42 x `{id, name, vendor ('nvidia'/'amd'), perf, defaultVram}`; `perf` relative to RTX 5060 Ti = 1.0 | yes; `defaultVram` seeds the editable VRAM field |
| `cpus` | 57 x `{id, name, group, perf}` | yes |
| `buildBaselines` | 9 x `{avg, low, peak, gpuPerf, cpuPerf, cpuW, gpuW, vramNeed, ramNeed, amdPenalty, nvPenalty, baseStab}` keyed by build id | yes (`peak`, `cpuW`, `baseStab` are not used) |
| `measuredRtOffMedianFpsByGpu` | `{buildId: {gpuId: fps}}` for 6 builds | yes, exact GPU match only |
| `_about`, `fallbackBaseline`, `formula` | strings / object of strings describing BuildWatch's original estimator | no (documentation) |

## Differences from BuildWatch's original estimator (`formula` in the model)

actiVIty kept the core multiplication but dropped or simplified parts:

- Measured path: BuildWatch interpolated measured FPS by GPU perf within a vendor and extrapolated; actiVIty only uses an exact GPU id match and shows it as is.
- 1% low: original also multiplied by `cpuFactor^0.45` and `0.88` for sub-4060 cards; actiVIty does not.
- Dropped outputs: `peak`, `low01`, `medianFrameMs`, `stability`, `verdict`, `bottleneck`, `stutterRisk`.
- Dropped `fallbackBaseline`: builds without a baseline cannot be estimated.
- Dropped the fake "AI analysis" progress messages (`uiTheatre`).
- Added the ±25% range and the per-factor explanations.

## How to update the model

1. Edit `research/buildwatch/estimator-model.json` (add a GPU/CPU, a baseline keyed by the build's `builds.id`, or measured FPS keyed by build id then GPU id).
2. Keep `gpu.vendor` to `nvidia` or `amd` (the TS type also allows `intel`; RT then uses the 0.74 multiplier).
3. Rebuild and restart the server: the file is compiled in with `include_str!`, so a running server keeps the old model.
4. If you change the shape, update the interfaces in `web/src/lib/estimator.ts`.
5. Open `/estimate`, pick the build, and check the factor list.

## Release timer (not the estimator)

`SinceRelease.svelte` on the home page shows one hard-coded timer, "Since EXE was released", counting up from `2026-11-23T14:36:00Z`. It is not computed from scores. The "Playable ETA" countdown that used to sit beside it was removed; `builds.json` still carries the old BuildWatch constants (`siteConstants.exeReleasedAt`, `playableEtaTarget`, `playablePredictionLabel`), which nothing reads.

## Gotchas / known inconsistencies

- `cpuW` exists in every baseline but the CPU factor ignores it; `gpuW` is used.
- The "Vendor support" text says "tuned for AMD" or "tuned for NVIDIA" based only on whether `nvPenalty < 1`.
- Measured numbers are medians; the projection is an average. The page labels them, but they are not the same statistic.
- `larpcity` and `oceandrive` (the top builds) have no baseline, so they cannot be selected.
- `_about` says "Purely client-side heuristic; no server." That still holds for computation; the server only serves the file.

## Related

- [README.md](README.md), [seed-data.md](seed-data.md), [scoring.md](scoring.md)
- [../frontend/routes.md](../frontend/routes.md), [../frontend/components.md](../frontend/components.md)
- [../backend/api.md](../backend/api.md)
