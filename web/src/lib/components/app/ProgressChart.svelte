<script lang="ts">
	import type { ProgressDay } from '#lib/api.js';
	import VendorIcon from './brand/VendorIcon.svelte';
	import { t, i18n } from '#lib/i18n/index.svelte.js';

	// One vendor's best verified score per day, drawn the Framework5 way (framework5 charts.js
	// `drawLine`, redone in Svelte so the line can break at a rescore): a monotone accent line with
	// an opaque fade, a recessive grid, a dashed hover guide with a ringed dot and the framework
	// tooltip. Days before a rescore are a dashed neutral line, kept apart from the rest.
	let {
		vendor,
		days,
		rescore,
		lo,
		hi
	}: { vendor: 'nvidia' | 'amd'; days: ProgressDay[]; rescore: string | null; lo: number; hi: number } = $props();

	const label = $derived(vendor === 'nvidia' ? 'NVIDIA' : 'AMD');
	const values = $derived(days.map((d) => d[vendor]?.score ?? null));
	const now = $derived(values.at(-1) ?? null);
	const cut = $derived(rescore ? days.findIndex((d) => d.date === rescore) : -1);
	const short = (d: string) => new Date(d + 'T12:00:00Z').toLocaleDateString(i18n.intl, { day: 'numeric', month: 'short', timeZone: 'UTC' });
	const long = (d: string) => new Date(d + 'T12:00:00Z').toLocaleDateString(i18n.intl, { weekday: 'short', day: 'numeric', month: 'short', timeZone: 'UTC' });

	let W = $state(0);
	let H = $state(0);
	const ticks = $derived.by(() => {
		const step = hi - lo > 40 ? 20 : 10;
		const out: number[] = [];
		for (let v = lo; v <= hi; v += step) out.push(v);
		return out;
	});
	const gutter = 40;
	const x0 = gutter;
	const x1 = $derived(W - 6);
	const y0 = 22;
	const y1 = $derived(H - 30);
	const n = $derived(days.length);
	const X = (i: number) => (n <= 1 ? (x0 + x1) / 2 : x0 + ((x1 - x0) * i) / (n - 1));
	const Y = (v: number) => y1 - ((v - lo) / (hi - lo || 1)) * (y1 - y0);
	const r2 = (v: number) => Math.round(v * 100) / 100;
	const crisp = (v: number) => Math.round(v) + 0.5;

	function monotone(p: [number, number][]) {
		const m = p.length;
		if (!m) return '';
		if (m === 1) return `M${r2(p[0][0])},${r2(p[0][1])}`;
		const dx: number[] = [];
		const s: number[] = [];
		const tg: number[] = [];
		for (let i = 0; i < m - 1; i++) {
			dx[i] = p[i + 1][0] - p[i][0];
			s[i] = (p[i + 1][1] - p[i][1]) / dx[i];
		}
		tg[0] = s[0];
		tg[m - 1] = s[m - 2];
		for (let i = 1; i < m - 1; i++) {
			tg[i] = s[i - 1] * s[i] <= 0 ? 0 : (3 * (dx[i - 1] + dx[i])) / ((2 * dx[i] + dx[i - 1]) / s[i - 1] + (dx[i] + 2 * dx[i - 1]) / s[i]);
		}
		let d = `M${r2(p[0][0])},${r2(p[0][1])}`;
		for (let i = 0; i < m - 1; i++) {
			const h = dx[i] / 3;
			d += `C${r2(p[i][0] + h)},${r2(p[i][1] + tg[i] * h)} ${r2(p[i + 1][0] - h)},${r2(p[i + 1][1] - tg[i + 1] * h)} ${r2(p[i + 1][0])},${r2(p[i + 1][1])}`;
		}
		return d;
	}

	// Runs of consecutive days with a value, split at the rescore.
	const runs = $derived.by(() => {
		if (!W || !H) return [];
		const out: { old: boolean; pts: [number, number][] }[] = [];
		let cur: { old: boolean; pts: [number, number][] } | null = null;
		values.forEach((v, i) => {
			const old = cut > 0 && i < cut;
			if (v == null || (cur && cur.old !== old)) cur = null;
			if (v == null) return;
			if (!cur) out.push((cur = { old, pts: [] }));
			cur.pts.push([X(i), Y(v)]);
		});
		return out;
	});

	const labelEvery = $derived.by(() => {
		const lw = Math.max(48, ...days.map((d) => short(d.date).length * 7)) + 16;
		return Math.max(1, Math.ceil(n / Math.max(1, Math.floor((x1 - x0) / lw) + 1)));
	});
	const shown = (i: number) => (i === n - 1 ? (n - 1) % labelEvery >= labelEvery * 0.6 || (n - 1) % labelEvery === 0 : i % labelEvery === 0);

	let idx = $state<number | null>(null);
	let plot: HTMLDivElement | undefined = $state();
	let tip: HTMLDivElement | undefined = $state();
	let tipPos = $state({ left: 0, top: 0, arrow: 0, below: false });
	const hv = $derived(idx == null ? null : values[idx]);
	$effect(() => {
		if (idx == null || !tip) return;
		const x = X(idx);
		const y = hv == null ? y1 : Y(hv);
		const w = tip.offsetWidth;
		const h = tip.offsetHeight;
		const left = Math.max(-8, Math.min(x - w / 2, W - w + 8));
		let top = y - h - 18;
		let below = false;
		if (top < -12) {
			top = y + 18;
			below = true;
		}
		tipPos = { left, top, arrow: Math.max(14, Math.min(w - 14, x - left)), below };
	});

	function at(e: PointerEvent) {
		const r = plot!.getBoundingClientRect();
		idx = Math.max(0, Math.min(n - 1, Math.round((e.clientX - r.left - x0) / ((x1 - x0) / Math.max(1, n - 1)))));
	}
	function key(e: KeyboardEvent) {
		const k = { ArrowLeft: -1, ArrowRight: 1 }[e.key];
		if (k) idx = Math.max(0, Math.min(n - 1, (idx ?? n - 1) + (idx == null ? 0 : k)));
		else if (e.key === 'Home') idx = 0;
		else if (e.key === 'End') idx = n - 1;
		else if (e.key === 'Escape') idx = null;
		else return;
		e.preventDefault();
	}

	let entering = $state(true);
	const lens = $state<Record<number, number>>({});
	$effect(() => {
		if (!runs.length) return;
		const id = requestAnimationFrame(() => requestAnimationFrame(() => (entering = false)));
		return () => cancelAnimationFrame(id);
	});
	function len(node: SVGPathElement, i: number) {
		const set = () => (lens[i] = Math.ceil(node.getTotalLength()) + 1);
		set();
		return { update: set };
	}

	const summary = $derived(
		t('progress.chartLabel', {
			vendor: label,
			from: days[0] ? short(days[0].date) : '',
			to: days.at(-1) ? short(days.at(-1)!.date) : '',
			value: now ?? '–'
		})
	);
</script>

<!-- svelte-ignore a11y_no_noninteractive_tabindex, a11y_no_noninteractive_element_interactions -->
<figure
	class="f5-chart m-0 min-w-0"
	class:is-entering={entering}
	aria-label={summary}
	aria-roledescription="chart"
	tabindex="0"
	onkeydown={key}
	onblur={() => (idx = null)}
>
	<div class="f5-chart__head !items-center">
		<span class="inline-flex items-center gap-2 font-ui text-[13px] text-text-2">
			<VendorIcon {vendor} class={vendor === 'nvidia' ? '' : '!h-3 !w-[49px]'} />{vendor === 'nvidia' ? 'NVIDIA' : ''}
		</span>
		<span class="type-heading text-[28px] leading-none tabular-nums text-text">
			{now ?? '–'}<span class="text-[0.55em] text-text-2">%</span>
		</span>
	</div>
	<div
		class="f5-chart__plot"
		style:--f5-chart-h="220px"
		bind:this={plot}
		bind:clientWidth={W}
		bind:clientHeight={H}
		onpointermove={at}
		onpointerdown={at}
		onpointerleave={() => (idx = null)}
		role="presentation"
	>
		{#if W && H}
			<svg aria-hidden="true" focusable="false">
				<defs>
					<linearGradient id="f5-progress-{vendor}" x1="0" y1="0" x2="0" y2="1" class="f5-tone-accent">
						<stop offset="0" class="f5-chart__area-top" />
						<stop offset="1" class="f5-chart__area-bottom" />
					</linearGradient>
				</defs>
				<g>
					{#each runs as r, i (i)}
						{#if !r.old && r.pts.length > 1}
							<path class="f5-chart__area" fill="url(#f5-progress-{vendor})" d="{monotone(r.pts)}L{r2(r.pts.at(-1)![0])},{y1}L{r2(r.pts[0][0])},{y1}Z" />
						{/if}
					{/each}
				</g>
				<g class="f5-chart__grid">
					{#each ticks as v, k (v)}
						<line x1={x0} x2={x1} y1={crisp(Y(v))} y2={crisp(Y(v))} class={k === 0 ? 'is-base' : undefined} />
					{/each}
				</g>
				<g class="f5-chart__axis">
					{#each ticks as v (v)}
						<text x={x0 - 12} y={Y(v)} text-anchor="end" dominant-baseline="middle">{v}%</text>
					{/each}
					{#each days as d, i (d.date)}
						{#if shown(i)}
							<text x={X(i)} y={y1 + 12} dominant-baseline="hanging" text-anchor={i === 0 ? 'start' : i === n - 1 ? 'end' : 'middle'} class:is-active={idx === i}>{short(d.date)}</text>
						{/if}
					{/each}
				</g>
				{#if cut > 0}
					{@const mx = crisp((X(cut - 1) + X(cut)) / 2)}
					<line class="f5-chart__guide" x1={mx} x2={mx} y1={y0 - 6} y2={y1} />
					<g class="f5-chart__axis"><text x={mx + 6} y={y0 - 10} class="is-highlight">{t('progress.rescored')}</text></g>
				{/if}
				<g>
					{#each runs as r, i (i)}
						{#if r.pts.length === 1}
							<circle cx={r.pts[0][0]} cy={r.pts[0][1]} r="3" class="f5-chart__end {r.old ? 'f5-tone-2' : 'f5-tone-accent'}" />
						{:else}
							<path use:len={i} d={monotone(r.pts)} class="f5-chart__line {r.old ? 'f5-tone-2 is-dash' : 'f5-tone-accent'}" style:--len={lens[i]} />
						{/if}
					{/each}
				</g>
				{#if idx != null}
					<g>
						<line class="f5-chart__guide" x1={crisp(X(idx))} x2={crisp(X(idx))} y1={y0} y2={y1} />
						{#if hv != null}
							<g class={cut > 0 && idx < cut ? 'f5-tone-2' : 'f5-tone-accent'} transform="translate({r2(X(idx))} {r2(Y(hv))})">
								{#if !(cut > 0 && idx < cut)}<circle r="11" class="f5-chart__halo" />{/if}
								<circle r="5.5" class="f5-chart__dot" />
							</g>
						{/if}
					</g>
				{/if}
			</svg>
			<div
				bind:this={tip}
				class="f5-chart__tip"
				class:is-on={idx != null}
				class:is-below={tipPos.below}
				style:left="{tipPos.left}px"
				style:top="{tipPos.top}px"
				style:--arrow-x="{tipPos.arrow}px"
				aria-hidden="true"
			>
				{#if idx != null}
					{@const b = days[idx][vendor]}
					<p class="f5-chart__tip-title">{long(days[idx].date)}{cut > 0 && idx < cut ? ` · ${t('progress.oldTest')}` : ''}</p>
					<div class="f5-chart__tip-row {cut > 0 && idx < cut ? 'f5-tone-2' : 'f5-tone-accent'}">
						<i class="f5-legend__key f5-legend__key--{cut > 0 && idx < cut ? 'dash' : 'line'}"></i>
						<span>{b?.name ?? t('progress.none')}</span>
						<b>{b ? `${b.score}%` : '–'}</b>
					</div>
				{/if}
			</div>
		{/if}
	</div>
	<div class="f5-visually-hidden">
		<table>
			<caption>{summary}</caption>
			<tbody>
				{#each days as d (d.date)}
					<tr><th scope="row">{long(d.date)}</th><td>{d[vendor] ? `${d[vendor]!.score}% (${d[vendor]!.name})` : t('progress.none')}</td></tr>
				{/each}
			</tbody>
		</table>
	</div>
	<p class="f5-visually-hidden" aria-live="polite">{idx != null ? `${long(days[idx].date)}: ${hv ?? '–'}%` : ''}</p>
</figure>
