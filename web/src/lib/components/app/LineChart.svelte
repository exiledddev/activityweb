<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	// Small SVG line chart. Marks use --chart-N only; axes and grid stay monochrome
	// (knowledge/16 "Charts", knowledge/18). 2px lines, recessive grid, crosshair + tooltip on hover.
	export interface Series {
		name: string;
		color: string; // a CSS var, e.g. 'var(--chart-1)'
		points: { x: number; y: number | null; label?: string }[];
		dashed?: boolean;
	}

	let {
		series,
		yMin = 0,
		yMax = 100,
		yTicks = [0, 25, 50, 75, 100],
		yFormat = (v: number) => String(v),
		xFormat = (v: number) => String(v),
		height = 220,
		ariaLabel,
		stepped = false
	}: {
		series: Series[];
		yMin?: number;
		yMax?: number;
		yTicks?: number[];
		yFormat?: (v: number) => string;
		xFormat?: (v: number) => string;
		height?: number;
		ariaLabel: string;
		stepped?: boolean;
	} = $props();

	let width = $state(600);
	const pad = { l: 40, r: 16, t: 12, b: 28 };
	const xs = $derived([...new Set(series.flatMap((s) => s.points.map((p) => p.x)))].sort((a, b) => a - b));
	const xMin = $derived(xs[0] ?? 0);
	const xMax = $derived(xs[xs.length - 1] ?? 1);
	const sx = (x: number) => pad.l + ((x - xMin) / (xMax - xMin || 1)) * (width - pad.l - pad.r);
	const sy = (y: number) => pad.t + (1 - (y - yMin) / (yMax - yMin || 1)) * (height - pad.t - pad.b);

	function path(points: Series['points']) {
		let d = '';
		let prev: { x: number; y: number } | null = null;
		for (const p of points) {
			if (p.y === null) {
				prev = null;
				continue;
			}
			const X = sx(p.x);
			const Y = sy(p.y);
			if (!prev) d += `M${X},${Y}`;
			else if (stepped) d += `H${X}V${Y}`;
			else d += `L${X},${Y}`;
			prev = { x: X, y: Y };
		}
		return d;
	}

	const xTickVals = $derived.by(() => {
		if (xs.length <= 6) return xs;
		const n = 5;
		return Array.from({ length: n }, (_, i) => xs[Math.round((i * (xs.length - 1)) / (n - 1))]);
	});

	let hover = $state<number | null>(null);
	function onMove(e: PointerEvent) {
		const rect = (e.currentTarget as SVGElement).getBoundingClientRect();
		const px = e.clientX - rect.left;
		let best = 0;
		let bd = Infinity;
		xs.forEach((x, i) => {
			const d = Math.abs(sx(x) - px);
			if (d < bd) {
				bd = d;
				best = i;
			}
		});
		hover = best;
	}
	const hx = $derived(hover === null ? null : xs[hover]);
	const hoverRows = $derived(
		hx === null
			? []
			: series.map((s) => {
					// stepped: last value at or before hx
					const pts = s.points.filter((p) => p.x <= hx && p.y !== null);
					const p = stepped ? pts[pts.length - 1] : s.points.find((q) => q.x === hx);
					return { s, p };
				})
	);
</script>

<div class="flex flex-col gap-2">
	{#if series.length > 1}
		<ul class="m-0 flex list-none flex-wrap gap-4 p-0 font-ui text-[13px] text-text-2" aria-label={t('chart.legend')}>
			{#each series as s (s.name)}
				<li class="flex items-center gap-1.5">
					<svg width="18" height="8" aria-hidden="true"><line x1="0" y1="4" x2="18" y2="4" stroke={s.color} stroke-width="2" stroke-dasharray={s.dashed ? '4 3' : undefined} /></svg>
					{s.name}
				</li>
			{/each}
		</ul>
	{/if}
	<div class="relative" bind:clientWidth={width}>
		<svg
			{width}
			{height}
			role="img"
			aria-label={ariaLabel}
			class="block touch-none select-none"
			onpointermove={onMove}
			onpointerleave={() => (hover = null)}
		>
			{#each yTicks as t (t)}
				<line x1={pad.l} x2={width - pad.r} y1={sy(t)} y2={sy(t)} stroke="var(--line)" stroke-width="1" />
				<text x={pad.l - 8} y={sy(t)} dy="0.32em" text-anchor="end" font-size="12" fill="var(--text-3)">{yFormat(t)}</text>
			{/each}
			{#each xTickVals as t, i (i)}
				<text x={sx(t)} y={height - 8} text-anchor={i === 0 ? 'start' : i === xTickVals.length - 1 ? 'end' : 'middle'} font-size="12" fill="var(--text-3)">{xFormat(t)}</text>
			{/each}
			{#if hx !== null}
				<line x1={sx(hx)} x2={sx(hx)} y1={pad.t} y2={height - pad.b} stroke="var(--line-strong)" stroke-width="1" />
			{/if}
			{#each series as s (s.name)}
				<path d={path(s.points)} fill="none" stroke={s.color} stroke-width="2" stroke-linejoin="round" stroke-linecap="round" stroke-dasharray={s.dashed ? '5 4' : undefined} />
				{#if s.points.filter((p) => p.y !== null).length < 12}
					{#each s.points as p, i (i)}
						{#if p.y !== null}<circle cx={sx(p.x)} cy={sy(p.y)} r="4" fill={s.color} stroke="var(--panel)" stroke-width="2" />{/if}
					{/each}
				{/if}
			{/each}
			{#each hoverRows as { s, p } (s.name)}
				{#if p && p.y !== null}<circle cx={sx(hx!)} cy={sy(p.y)} r="5" fill={s.color} stroke="var(--panel)" stroke-width="2" />{/if}
			{/each}
		</svg>
		{#if hx !== null}
			<div
				class="pointer-events-none absolute top-0 z-10 flex min-w-[140px] flex-col gap-1 rounded-[12px] bg-tooltip px-3 py-2 text-[14px] font-semibold text-tooltip-text shadow-[0_8px_24px_-8px_rgba(0,0,0,.6)]"
				style:left="{Math.min(Math.max(sx(hx) + 12, 0), width - 170)}px"
			>
				<span class="opacity-75">{hoverRows.find((r) => r.p?.label)?.p?.label ?? xFormat(hx)}</span>
				{#each hoverRows as { s, p } (s.name)}
					<span class="flex justify-between gap-4"><span>{s.name}</span><span class="tabular-nums">{p && p.y !== null ? yFormat(p.y) : t('common.notMeasured')}</span></span>
				{/each}
			</div>
		{/if}
	</div>
</div>
