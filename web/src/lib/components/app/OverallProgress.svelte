<script lang="ts">
	import type { BuildSummary } from '#lib/api.js';
	import { buildIcons, progressColor } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import VendorIcon from './brand/VendorIcon.svelte';
	import { t } from '#lib/i18n/index.svelte.js';
	import Rich from '#lib/i18n/Rich.svelte';

	// Overall progress per vendor: the best VERIFIED actiVIty score. Each verified build is a tick on
	// the bar, with its icon above it. Estimated builds never move the bar.
	let { builds }: { builds: BuildSummary[] } = $props();

	const ICON = 26;
	const ROW = 46;
	const MAX_ROWS = 5;

	let width = $state(0);

	type Placed = { b: BuildSummary; score: number; row: number };

	function lanes(vendor: 'nvidia' | 'amd') {
		const list = builds
			.filter((b) => b.verified && !b.removedAt && b.vendors.includes(vendor) && b.score?.value != null)
			.map((b) => ({ b, score: b.score!.value as number }))
			.sort((a, z) => a.score - z.score);
		// Put each icon on the first row where it doesn't overlap the icon before it.
		const lastX: number[] = [];
		const placed: Placed[] = [];
		for (const it of list) {
			const x = (it.score / 100) * width;
			let row = lastX.findIndex((lx) => x - lx >= ICON + 4);
			if (row === -1) row = lastX.length;
			if (row >= MAX_ROWS) row = -1;
			if (row >= 0) lastX[row] = x;
			placed.push({ ...it, row });
		}
		const rows = Math.max(1, lastX.length);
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
<div class="hidden flex-col gap-7 phone:flex">
	{#each vendors as lane (lane.v)}
		<div class="grid grid-cols-[minmax(0,1fr)] items-end gap-x-5 gap-y-2 phone:grid-cols-[minmax(0,1fr)_auto]">
			<div bind:clientWidth={width} class="relative" style:height="{lane.rows * ROW + 14}px">
				{#if width}
					{#each lane.placed as p (p.b.id)}
						{@const x = (p.score / 100) * width}
						{#if p.row >= 0}
							{@const top = (lane.rows - 1 - p.row) * ROW}
							<a
								href="/builds/{p.b.id}"
								class="group absolute z-10 flex -translate-x-1/2 flex-col items-center gap-0.5"
								style:left="{x}px"
								style:top="{top}px"
								title="{p.b.name}: {p.score}%"
							>
								<Cover id={p.b.id} name={p.b.name} icons={buildIcons(p.b)} class="!h-[26px] !w-[26px] !rounded-[7px] !text-[11px] transition-transform duration-150 group-hover:-translate-y-0.5" />
								<span class="text-[10.5px] font-semibold tabular-nums text-text-2 group-hover:text-text">{p.score}%</span>
							</a>
							<span
								class="absolute w-px bg-line-strong"
								style:left="{x}px"
								style:top="{top + 40}px"
								style:bottom="0"
								aria-hidden="true"
							></span>
						{/if}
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
