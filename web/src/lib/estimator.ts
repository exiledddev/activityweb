// The actiVIty hardware estimator (research/buildwatch/estimator-model.json): a range, not one number, scaled from
// each build's fair-test FPS on the reference RTX 5050 Laptop (Series S, the console's own settings, ray tracing at
// its lowest), the same FPS its site score uses. A fair run (ours or a tester's) on the exact card and console profile is shown as measured instead. Factor texts are i18n keys
// (estimate.factor.*), read when estimate() runs inside a $derived, so they follow the language.

import { t } from '#lib/i18n/index.svelte.js';

export interface Gpu { id: string; name: string; vendor: 'nvidia' | 'amd' | 'intel'; perf: number; defaultVram: number }
export interface Cpu { id: string; name: string; group: string; perf: number }
export interface Baseline {
	avg: number; low: number; peak: number; gpuPerf: number; cpuPerf: number; cpuW: number; gpuW: number;
	vramNeed: number; ramNeed: number; amdPenalty: number; nvPenalty: number; baseStab: number;
	/** Where `avg` comes from: our fair run, a tester's fair run scaled to the reference PC, or old FPS x 0.86. */
	basis?: 'ours' | 'tester' | 'old';
}
export interface Model {
	gpus: Gpu[];
	cpus: Cpu[];
	buildBaselines: Record<string, Baseline>;
	/** Fair-test FPS (open world, ray tracing lowest) by build, console profile and exact card: our runs on the
	 * RTX 5050 Laptop and our testers' on their own PCs. */
	measuredFairFps: Record<string, Partial<Record<Console, Record<string, number>>>>;
	/** Baselines are Series S runs; seriesXOverS is Series X FPS / Series S FPS on the same PC, and
	 * seriesXOverSSmallVram the same on cards with less than smallVramGb of video memory. */
	consoleProfile: { baseline: Console; seriesXOverS: number; smallVramGb: number; seriesXOverSSmallVram: number };
}

export type Console = 'series-s' | 'series-x';

export interface Factor { label: string; value: number; why: string }
export interface Estimate {
	kind: 'measured' | 'projected';
	avg: number;
	low: number;
	high: number;
	onePercent: number;
	factors: Factor[];
	measuredFps: number | null;
	vramShortGb: number;
	basis: 'ours' | 'tester' | 'old';
}

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));

export function estimate(m: Model, buildId: string, gpu: Gpu, cpu: Cpu, ramGb: number, vramGb: number, rt: boolean, profile: Console = 'series-x'): Estimate | null {
	const base = m.buildBaselines[buildId];
	if (!base) return null;
	const factors: Factor[] = [];

	const gpuRatio = gpu.perf / base.gpuPerf;
	const gpuF = Math.pow(gpuRatio, base.gpuW);
	factors.push({ label: t('estimate.factor.gpu'), value: gpuF, why: t('estimate.factor.gpuWhy', { gpu: gpu.name, pct: Math.round(gpuRatio * 100) }) });

	// Entry-level cards lose extra frames; taken relative to the baseline card, which is one itself.
	const entry = (perf: number) => (perf < 0.66 ? Math.max(0.54, Math.pow(perf / 0.66, 0.78)) : 1);
	const sub = entry(gpu.perf) / entry(base.gpuPerf);
	if (sub < 1) factors.push({ label: t('estimate.factor.entry'), value: sub, why: t('estimate.factor.entryWhy') });

	const cpuF = cpu.perf < 0.85 ? Math.max(0.56, Math.pow(cpu.perf / 0.85, 0.72)) : Math.min(1.08, Math.pow(cpu.perf / base.cpuPerf, 0.22));
	factors.push({ label: t('estimate.factor.cpu'), value: cpuF, why: t('estimate.factor.cpuWhy', { cpu: cpu.name, rating: cpu.perf }) });

	const ramF = ramGb <= 8 ? 0.58 : ramGb < 16 ? 0.75 : ramGb < base.ramNeed ? Math.max(0.84, 1 - (base.ramNeed - ramGb) * 0.01) : 1;
	if (ramF < 1) factors.push({ label: t('estimate.factor.ram'), value: ramF, why: t('estimate.factor.ramWhy', { need: base.ramNeed }) });

	const short = Math.max(0, base.vramNeed - vramGb);
	const vramF = short > 0 ? Math.max(0.52, 1 - short * 0.052) : 1;
	if (vramF < 1) factors.push({ label: t('estimate.factor.vram'), value: vramF, why: t('estimate.factor.vramWhy', { need: base.vramNeed, have: vramGb }) });

	const vendorF = gpu.vendor === 'amd' ? base.amdPenalty : base.nvPenalty;
	if (vendorF !== 1) factors.push({ label: t('estimate.factor.vendor'), value: vendorF, why: t('estimate.factor.vendorWhy', { vendor: base.nvPenalty < 1 ? 'AMD' : 'NVIDIA' }) });

	const cp = m.consoleProfile;
	const smallVram = vramGb < cp.smallVramGb;
	const xOverS = smallVram ? cp.seriesXOverSSmallVram : cp.seriesXOverS;
	const consoleF = profile === cp.baseline ? 1 : profile === 'series-s' ? 1 / xOverS : xOverS;
	if (consoleF !== 1)
		factors.push({
			label: t('estimate.factor.console'),
			value: consoleF,
			why: smallVram
				? t('estimate.factor.consoleSmallVramWhy', { pct: Math.round(xOverS * 100), gb: cp.smallVramGb })
				: t('estimate.factor.consoleWhy', { pct: Math.round(xOverS * 100) })
		});

	const rtF = rt ? (gpu.vendor === 'amd' ? 0.66 : 0.74) : 1;
	if (rt) factors.push({ label: t('estimate.factor.rt'), value: rtF, why: t('estimate.factor.rtWhy') });

	// The fair test caps every build at 60 FPS.
	const avg = clamp(base.avg * gpuF * sub * cpuF * ramF * vramF * vendorF * consoleF * rtF, 1, 60);

	// A fair run (ours or a tester's) on this exact card and console profile, ray tracing at its lowest.
	const measured = !rt ? (m.measuredFairFps[buildId]?.[profile]?.[gpu.id] ?? null) : null;
	const onePercent = Math.max(0.4, Math.min(avg * 0.72, avg * (base.low / base.avg) * ramF));
	return {
		kind: measured !== null ? 'measured' : 'projected',
		avg: Math.round(avg * 10) / 10,
		low: Math.round(avg * 0.75 * 10) / 10,
		high: Math.round(avg * 1.25 * 10) / 10,
		onePercent: Math.round(onePercent * 10) / 10,
		factors,
		measuredFps: measured,
		vramShortGb: Math.round(short * 10) / 10,
		basis: base.basis ?? 'old'
	};
}
