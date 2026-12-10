<script lang="ts">
	import type { BuildSummary } from '#lib/api.js';
	import { buildIcons, progressColor } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import VendorIcon from './brand/VendorIcon.svelte';
	import { t } from '#lib/i18n/index.svelte.js';
	import Rich from '#lib/i18n/Rich.svelte';

	// Overall progress per vendor: the best VERIFIED actiVIty score. Each verified build is a tick on
	// the bar, with its icon above it on one of at most 3 rows. Icons slide sideways out of each
	// other's way and a thin leader line joins each to its tick. Estimated builds never move the bar.
	let { builds }: { builds: BuildSummary[] } = $props();

	const ICON = 20;
	const STEP = ICON + 3; // min centre-to-centre distance on a row
	const ROW = 32; // icon + score label
	const LEAD = 10; // room for leader lines between the lowest row and the bar
	const MAX_ROWS = 3;

	let width = $state(0);

	type Placed = { b: BuildSummary; score: number; row: number; tx: number; x: number };

	function lanes(vendor: 'nvidia' | 'amd') {
		const list = builds
			.filter((b) => b.verified && !b.removedAt && b.vendors.includes(vendor) && b.score?.value != null)
			.map((b) => ({ b, score: b.score!.value as number }))
			.sort((a, z) => a.score - z.score);
		// Each icon goes on the row where it needs the least nudge to the right (ties: lowest row).
		const rowsX: number[][] = [];
		const placed: Placed[] = [];
		for (const it of list) {
			const tx = (it.score / 100) * width;
			let row = 0;
			let bestShift = Infinity;
			for (let r = 0; r < MAX_ROWS; r++) {
				const last = rowsX[r]?.at(-1);
				const shift = last == null ? 0 : Math.max(0, last + STEP - tx);
				if (shift < bestShift - 0.5) {
					bestShift = shift;
					row = r;
				}
			}
			(rowsX[row] ??= []).push(tx + bestShift);
			placed.push({ ...it, row, tx, x: tx + bestShift });
		}
		// Then spread each row's icons evenly around their ticks: push overlapping pairs apart.
		for (let r = 0; r < rowsX.length; r++) {
			const row = placed.filter((p) => p.row === r);
			for (const p of row) p.x = p.tx;
			for (let n = 0; n < 60; n++) {
				let moved = false;
				for (let i = 0; i + 1 < row.length; i++) {
					const gap = row[i + 1].x - row[i].x;
					if (gap < STEP - 0.01) {
						const d = (STEP - gap) / 2;
						row[i].x -= d;
						row[i + 1].x += d;
						moved = true;
					}
				}
				for (const p of row) p.x = Math.min(Math.max(p.x, ICON / 2), width - ICON / 2);
				if (!moved) break;
			}
		}
		const rows = Math.max(1, rowsX.length);
		const best = list.length ? Math.max(...list.map((i) => i.score)) : null;
		return { placed, rows, best, count: list.length };
	}

	const vendors = $derived(
		(['nvidia', 'amd'] as const).map((v) => ({ v, label: v === 'nvidia' ? 'NVIDIA' : 'AMD', ...lanes(v) }))
	);
</script>

<!-- Phone: one compact row per vendor (logo, ticked bar, best score). -->
<div class="flex flex-col gap-3 phone:hidden">
	{#each vendors as lane (lane.v)}
		<div class="grid grid-cols-[44px_minmax(0,1fr)_auto] items-center gap-3">
			<span class="inline-flex items-center text-text-2"><VendorIcon vendor={lane.v} class={lane.v === 'nvidia' ? '!size-5' : ''} /></span>
			<div
				class="relative h-2.5 overflow-hidden rounded-full bg-sunken"
				role="progressbar"
				aria-label={t('progress.barLabel', { vendor: lane.label })}
				aria-valuemin={0}
				aria-valuemax={100}
				aria-valuenow={lane.best ?? undefined}
			>
				<span class="block h-full rounded-full" style:width="{lane.best ?? 0}%" style:background={progressColor(lane.best)}></span>
				{#each lane.placed as p (p.b.id)}
					<span class="absolute inset-y-0 w-px bg-white/80 mix-blend-overlay" style:left="{p.score}%" aria-hidden="true"></span>
				{/each}
			</div>
			<span class="type-heading min-w-[52px] text-right text-[24px] leading-none tabular-nums" style:color={progressColor(lane.best)}>
				{lane.best ?? '–'}<span class="text-[14px]">%</span>
			</span>
		</div>
	{/each}
	<p class="m-0 text-center text-[11px] text-text-3"><Rich k="progress.phoneNote" boldClass="font-semibold text-text-2" /></p>
</div>

<!-- Wider screens: every verified build's icon above its tick. -->
<div class="hidden flex-col gap-5 phone:flex">
	{#each vendors as lane (lane.v)}
		<div class="grid grid-cols-[minmax(0,1fr)] items-end gap-x-5 gap-y-2 phone:grid-cols-[minmax(0,1fr)_auto]">
			<div bind:clientWidth={width} class="relative" style:height="{lane.rows * ROW + LEAD + 12}px">
				{#if width}
					<svg class="pointer-events-none absolute inset-0 h-full w-full overflow-visible" aria-hidden="true">
						{#each lane.placed as p (p.b.id)}
							<line
								x1={p.x}
								y1={(lane.rows - 1 - p.row) * ROW + ROW}
								x2={p.tx}
								y2={lane.rows * ROW + LEAD}
								class="stroke-line-strong"
								stroke-width="1"
							/>
						{/each}
					</svg>
					{#each lane.placed as p (p.b.id)}
						<a
							href="/builds/{p.b.id}"
							class="group absolute z-10 flex -translate-x-1/2 flex-col items-center gap-px"
							style:left="{p.x}px"
							style:top="{(lane.rows - 1 - p.row) * ROW}px"
							title="{p.b.name}: {p.score}%"
						>
							<Cover id={p.b.id} name={p.b.name} icons={buildIcons(p.b)} class="!h-[20px] !w-[20px] !rounded-[6px] !text-[9px] transition-transform duration-150 ease-out group-hover:-translate-y-0.5" />
							<span class="text-[9px] leading-[11px] font-semibold tabular-nums text-text-2 group-hover:text-text">{p.score}%</span>
						</a>
					{/each}
				{/if}
				<div
					class="absolute inset-x-0 bottom-0 h-3 overflow-hidden rounded-full bg-sunken"
					role="progressbar"
					aria-label={t('progress.barLabel', { vendor: lane.label })}
					aria-valuemin={0}
					aria-valuemax={100}
					aria-valuenow={lane.best ?? undefined}
				>
					<span class="block h-full rounded-full" style:width="{lane.best ?? 0}%" style:background={progressColor(lane.best)}></span>
					{#each lane.placed as p (p.b.id)}
						<span class="absolute inset-y-0 w-0.5 -translate-x-1/2 bg-white/80 mix-blend-overlay" style:left="{p.score}%" aria-hidden="true"></span>
					{/each}
				</div>
			</div>
			<div class="flex items-center justify-between gap-3 phone:flex-col phone:items-end phone:gap-1">
				<span class="inline-flex items-center gap-1.5 text-[12px] font-semibold text-text-2"><VendorIcon vendor={lane.v} />{lane.v === 'nvidia' ? 'NVIDIA' : ''}</span>
				<span class="type-number leading-none tabular-nums" style:color={progressColor(lane.best)}>
					{lane.best ?? '–'}<span class="text-[0.55em]">%</span>
				</span>
			</div>
		</div>
	{/each}
	<p class="m-0 text-center text-[12px] text-text-3">
		<Rich k="progress.note" boldClass="font-semibold text-text-2" />
	</p>
</div>
