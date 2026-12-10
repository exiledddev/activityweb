<script lang="ts">
	import type { BuildSummary } from '#lib/api.js';
	import { buildIcons, progressColor } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import VendorIcon from './brand/VendorIcon.svelte';
	import { t } from '#lib/i18n/index.svelte.js';
	import Rich from '#lib/i18n/Rich.svelte';

	// Overall progress per vendor as a pie: the filled part is the best VERIFIED actiVIty score.
	// Verified builds are sorted by score; each build that raised the best gets a slice as big as
	// its gain over the previous best (the first build's slice is its own score). Builds that only
	// matched the best get no slice and are listed under the pie. Estimated builds never count.
	let { builds }: { builds: BuildSummary[] } = $props();

	type Slice = { b: BuildSummary; score: number; gain: number; from: number };

	// Geometry as fractions of the square's side, so the pie scales with its box.
	const R_OUT = 0.3;
	const R_IN = 0.19;
	const ORBITS = [0.37, 0.435, 0.5];
	const ICON = 24;

	let size = $state(0);
	let hover = $state<string | null>(null);

	function pie(vendor: 'nvidia' | 'amd') {
		const list = builds
			.filter((b) => b.verified && !b.removedAt && b.vendors.includes(vendor) && b.score?.value != null)
			.map((b) => ({ b, score: b.score!.value as number }))
			.sort((a, z) => a.score - z.score || a.b.name.localeCompare(z.b.name));
		const slices: Slice[] = [];
		const matched: { b: BuildSummary; score: number }[] = [];
		let best = 0;
		for (const it of list) {
			const gain = it.score - best;
			if (gain > 0) {
				slices.push({ ...it, gain, from: best });
				best = it.score;
			} else matched.push(it);
		}
		return { slices, matched, best: list.length ? best : null };
	}

	const vendors = $derived(
		(['nvidia', 'amd'] as const).map((v) => ({ v, label: v === 'nvidia' ? 'NVIDIA' : 'AMD', ...pie(v) }))
	);

	// Angle of a percentage, clockwise from 12 o'clock.
	const ang = (pct: number) => (pct / 100) * Math.PI * 2 - Math.PI / 2;
	const pt = (pct: number, r: number) => [0.5 + r * Math.cos(ang(pct)), 0.5 + r * Math.sin(ang(pct))];

	/** Donut segment between two percentages, in the 0..1 box. */
	function arc(a: number, z: number) {
		if (z - a >= 100) z = a + 99.999;
		const big = z - a > 50 ? 1 : 0;
		const [x1, y1] = pt(a, R_OUT);
		const [x2, y2] = pt(z, R_OUT);
		const [x3, y3] = pt(z, R_IN);
		const [x4, y4] = pt(a, R_IN);
		return `M${x1} ${y1}A${R_OUT} ${R_OUT} 0 ${big} 1 ${x2} ${y2}L${x3} ${y3}A${R_IN} ${R_IN} 0 ${big} 0 ${x4} ${y4}Z`;
	}

	/** Put each slice's icon on the nearest orbit where it clears the icon before it. */
	function place(slices: Slice[], px: number) {
		const last: (number | null)[] = ORBITS.map(() => null);
		return slices.map((s) => {
			const mid = s.from + s.gain / 2;
			let orbit = -1;
			if (px) {
				for (let i = 0; i < ORBITS.length; i++) {
					const prev = last[i];
					const gapPx = prev == null ? Infinity : ((mid - prev) / 100) * Math.PI * 2 * ORBITS[i] * px;
					if (gapPx >= ICON + 3) {
						orbit = i;
						last[i] = mid;
						break;
					}
				}
			}
			const [x, y] = orbit >= 0 ? pt(mid, ORBITS[orbit]) : [0, 0];
			const [lx, ly] = pt(mid, R_OUT + 0.012);
			return { ...s, mid, orbit, x, y, lx, ly };
		});
	}
</script>

<div class="grid grid-cols-1 gap-6 phone:grid-cols-2 phone:gap-4">
	{#each vendors as lane (lane.v)}
		{@const placed = place(lane.slices, size)}
		<figure class="m-0 flex flex-col items-center gap-2">
			<div
				bind:clientWidth={size}
				class="relative aspect-square w-full max-w-[400px]"
				role="img"
				aria-label={t('progress.pieLabel', { vendor: lane.label, value: lane.best ?? 0 })}
			>
				<svg viewBox="0 0 1 1" class="absolute inset-0 h-full w-full overflow-visible" aria-hidden="true">
					<path d={arc(0, 100)} class="fill-sunken" />
					{#each placed as p (p.b.id)}
						{#if p.orbit > 0}
							{@const [ix, iy] = pt(p.mid, ORBITS[p.orbit] - (ICON / 2 + 2) / Math.max(size, 1))}
							<line x1={p.lx} y1={p.ly} x2={ix} y2={iy} class="stroke-line-strong" stroke-width={1 / Math.max(size, 1)} />
						{/if}
					{/each}
					{#each placed as p (p.b.id)}
						<path
							d={arc(p.from, p.from + p.gain)}
							fill={progressColor(p.score)}
							class="stroke-panel transition-opacity duration-150 ease-out"
							stroke-width={2 / Math.max(size, 1)}
							stroke-linejoin="round"
							opacity={hover && hover !== p.b.id ? 0.35 : 1}
						/>
					{/each}
				</svg>

				<!-- Centre: vendor and best verified score. -->
				<div class="pointer-events-none absolute inset-0 flex flex-col items-center justify-center gap-0.5">
					<span class="inline-flex items-center gap-1.5 text-[12px] font-semibold text-text-2">
						<VendorIcon vendor={lane.v} />{lane.v === 'nvidia' ? 'NVIDIA' : ''}
					</span>
					<span class="type-number leading-none tabular-nums" style:color={progressColor(lane.best)}>
						{lane.best ?? '–'}<span class="text-[0.55em]">%</span>
					</span>
				</div>

				{#if size}
					{#each placed as p (p.b.id)}
						{#if p.orbit >= 0}
							<a
								href="/builds/{p.b.id}"
								class="group absolute z-10 -translate-x-1/2 -translate-y-1/2"
								style:left="{p.x * 100}%"
								style:top="{p.y * 100}%"
								title={t('progress.sliceTip', { name: p.b.name, score: p.score, gain: p.gain })}
								onmouseenter={() => (hover = p.b.id)}
								onmouseleave={() => (hover = null)}
								onfocus={() => (hover = p.b.id)}
								onblur={() => (hover = null)}
							>
								<Cover
									id={p.b.id}
									name={p.b.name}
									icons={buildIcons(p.b)}
									class="!h-[24px] !w-[24px] !rounded-[7px] !text-[10px] transition-transform duration-150 ease-out group-hover:scale-110"
								/>
							</a>
						{/if}
					{/each}
				{/if}
			</div>

			{#if lane.matched.length}
				<figcaption class="flex flex-wrap items-center justify-center gap-1.5 text-[11px] text-text-3">
					<span>{t('progress.matched')}</span>
					{#each lane.matched as m (m.b.id)}
						<a href="/builds/{m.b.id}" title="{m.b.name}: {m.score}%">
							<Cover id={m.b.id} name={m.b.name} icons={buildIcons(m.b)} class="!h-[20px] !w-[20px] !rounded-[6px] !text-[9px]" />
						</a>
					{/each}
				</figcaption>
			{/if}
		</figure>
	{/each}
</div>
<p class="m-0 mt-3 text-center text-[12px] text-text-3">
	<Rich k="progress.pieNote" boldClass="font-semibold text-text-2" />
</p>
