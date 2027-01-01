<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import Cover from '#lib/components/app/Cover.svelte';
	import Confidence from '#lib/components/app/Confidence.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { navigate } from '#lib/nav.js';
	import { page } from '$app/state';
	import { num, vendorLabel, osLabel, basisLabel, buildIcons } from '#lib/format.js';
	import type { BuildDetail } from '#lib/api.js';
	import type { PageProps } from './$types';
	import { t } from '#lib/i18n/index.svelte.js';

	let { data }: PageProps = $props();
	const builds = $derived(data.overview?.builds ?? []);
	const sides = $derived([data.left, data.right] as (BuildDetail | null)[]);

	function pick(side: 'a' | 'b', id: string) {
		const u = new URL(page.url.href);
		u.searchParams.set(side, id);
		if (!u.searchParams.get(side === 'a' ? 'b' : 'a')) u.searchParams.set(side === 'a' ? 'b' : 'a', (side === 'a' ? data.b : data.a) ?? '');
		navigate(u.pathname + u.search, { reset: false });
	}
	function swap() {
		const u = new URL(page.url.href);
		u.searchParams.set('a', data.b ?? '');
		u.searchParams.set('b', data.a ?? '');
		navigate(u.pathname + u.search, { reset: false });
	}

	// Group titles and row labels are i18n keys.
	type Row = { label: string; get: (b: BuildDetail) => number | null; unit?: string; digits?: number; lowerIsBetter?: boolean; hint?: string };
	// The score's benchmark, or a tester's fair run (real FPS, their PC); old-test runs are shown on the build page only.
	const bench = (b: BuildDetail) => b.benchmarks.find((x) => {
		const s = x.detail?.specs as { scored?: boolean; fair?: boolean } | undefined;
		return s?.scored !== false || s?.fair === true;
	}) ?? null;
	const groups: { title: string; rows: Row[] }[] = [
		{
			title: 'compare.groupScore',
			rows: [
				{ label: 'common.activityScore', get: (b) => b.score?.value ?? null },
				...(['performance', 'pacing', 'stability', 'graphics', 'story'] as const).map((k) => ({
					label: `score.parts.${k}.label`,
					get: (b: BuildDetail) => b.score?.parts.find((p) => p.key === k)?.value ?? null,
					digits: 0
				})),
				{ label: 'common.oldScore', get: (b) => b.reportedScore }
			]
		},
		{
			title: 'compare.groupFrameRate',
			rows: [
				{ label: 'compare.average', get: (b) => bench(b)?.avgFps ?? b.metrics?.fps ?? null, unit: 'FPS', digits: 1 },
				{ label: 'compare.median', get: (b) => bench(b)?.medianFps ?? null, unit: 'FPS', digits: 1 },
				{ label: 'compare.low1', get: (b) => bench(b)?.low1Fps ?? null, unit: 'FPS', digits: 1 },
				{ label: 'compare.highest', get: (b) => bench(b)?.maxFps ?? null, unit: 'FPS', digits: 1 }
			]
		},
		{
			title: 'compare.groupFrameTimes',
			rows: [
				{ label: 'compare.medianFrame', get: (b) => bench(b)?.medianMs ?? null, unit: 'ms', digits: 1, lowerIsBetter: true },
				{ label: 'compare.p99', get: (b) => bench(b)?.p99Ms ?? null, unit: 'ms', digits: 1, lowerIsBetter: true },
				{
					label: 'compare.over50',
					get: (b) => {
						const x = bench(b);
						return x?.over50Ms != null && x.totalFrames ? (x.over50Ms / x.totalFrames) * 100 : null;
					},
					unit: '%',
					lowerIsBetter: true
				},
				{ label: 'compare.framesLogged', get: (b) => bench(b)?.totalFrames ?? null }
			]
		}
	];

	function fmt(v: number | null, r: Row) {
		if (v === null) return t('common.notMeasured');
		const n = r.digits ? (Number.isInteger(v) ? String(v) : v.toFixed(r.digits)) : num(v);
		const units: Record<string, string> = { '%': 'common.percent', FPS: 'common.fps', ms: 'common.ms' };
		return r.unit ? t(units[r.unit], { value: n }) : n;
	}
	function better(r: Row, i: number) {
		const [x, y] = sides.map((s) => (s ? r.get(s) : null));
		if (x === null || y === null || x === y) return false;
		const mine = i === 0 ? x : y;
		const other = i === 0 ? y : x;
		return r.lowerIsBetter ? mine < other : mine > other;
	}
	const rigs = $derived(sides.map((s) => (s ? bench(s)?.gpu ?? null : null)));
	const sameRig = $derived(rigs[0] && rigs[1] ? rigs[0].replace(/\s*\d+GB.*$/i, '') === rigs[1].replace(/\s*\d+GB.*$/i, '') : null);
</script>

<svelte:head><title>{t('compare.title')} · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<PageHeader eyebrow={t('compare.eyebrow')} title={t('compare.heading')}>
		{t('compare.intro')}
	</PageHeader>

	<div class="mx-auto grid w-full max-w-[820px] grid-cols-1 items-center gap-3 md:grid-cols-[minmax(0,1fr)_auto_minmax(0,1fr)]" data-reveal>
		{#each [['a', data.a], ['b', data.b]] as [side, id], i (side)}
			{#if i === 1}
				<Button variant="ghost" size="icon" aria-label={t('compare.swap')} onclick={swap} class="justify-self-center" icon="swap_horiz"></Button>
			{/if}
			<Select.Root type="single" value={id ?? ''} onValueChange={(v) => pick(side as 'a' | 'b', v)}>
				<Select.Trigger aria-label={t(side === 'a' ? 'compare.first' : 'compare.second')}>
					<span>{builds.find((x) => x.id === id)?.name ?? t('common.pickBuild')}</span>
				</Select.Trigger>
				<Select.Content>
					{#each builds as b (b.id)}<Select.Item value={b.id} label="{b.name} · {b.score?.value ?? '–'}" />{/each}
				</Select.Content>
			</Select.Root>
		{/each}
	</div>

	{#if sameRig === false}
		<div class="f5-alert f5-alert--warning mx-auto w-full max-w-[820px]" role="status" data-reveal>
			<span class="f5-alert__icon" aria-hidden="true"><span class="f5-icon">priority_high</span></span>
			<div class="f5-alert__body">{t('compare.differentRigs', { a: rigs[0] ?? '', b: rigs[1] ?? '' })}</div>
		</div>
	{/if}

	<div class="grid grid-cols-2 gap-2 phone:gap-6">
		{#each sides as s, i (i)}
			<Card.Root href={s ? `/builds/${s.id}` : undefined} bodyClass="max-phone:!p-4" data-reveal>
				{#if s}
					<div class="flex flex-col items-start gap-2 phone:flex-row phone:items-center phone:gap-3">
						<Cover id={s.id} name={s.name} icons={buildIcons(s)} />
						<div class="w-full min-w-0">
							<p class="m-0 text-[17px] font-bold leading-tight [overflow-wrap:anywhere] phone:truncate phone:text-[18px]">{s.name}</p>
							<p class="m-0 truncate font-ui text-[13px] text-text-3">{s.author} · {vendorLabel(s.vendors)} · {osLabel(s.os)}</p>
						</div>
					</div>
					<p class="type-number m-0">{s.score?.value ?? '–'}</p>
					<Confidence score={s.score} />
					<p class="m-0 font-ui text-[13px] text-text-3">{s.status} · {t(s.verified ? 'common.verified' : 'common.estimated')} · {bench(s)?.gpu ?? t('compare.noBenchmark')}</p>
				{:else}
					<p class="m-0 text-text-3">{t('compare.pickBuild')}</p>
				{/if}
			</Card.Root>
		{/each}
	</div>

	{#each groups as g (g.title)}
		<Card.Root class="gap-0" title={t(g.title)} data-reveal>
			{#each g.rows as r (r.label)}
				<div class="grid grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)_minmax(0,1fr)] items-center gap-3 border-b border-line py-3 text-[16px] first:pt-0 last:border-0 last:pb-0">
					<span class="tabular-nums {better(r, 0) ? 'font-bold text-text' : 'text-text-2'}">{sides[0] ? fmt(r.get(sides[0]), r) : '–'}</span>
					<span class="text-center font-ui text-[13px] text-text-3">{t(r.label)}</span>
					<span class="text-right tabular-nums {better(r, 1) ? 'font-bold text-text' : 'text-text-2'}">{sides[1] ? fmt(r.get(sides[1]), r) : '–'}</span>
				</div>
			{/each}
		</Card.Root>
	{/each}

	<Card.Root class="gap-0" title={t('compare.whereFrom')} data-reveal>
		{#each ['performance', 'pacing', 'stability', 'graphics', 'story'] as k (k)}
			<div class="grid grid-cols-2 gap-6 border-b border-line py-3 font-ui text-[13px] text-text-3 first:pt-0 last:border-0 last:pb-0">
				{#each sides as s, i (i)}
					{@const p = s?.score?.parts.find((x) => x.key === k)}
					<span class={i === 1 ? 'text-right' : ''}><b class="font-semibold text-text-2">{t(`score.parts.${k}.label`)}</b> · {p?.basis ? `${basisLabel(p.basis)} · ` : ''}{p?.note}</span>
				{/each}
			</div>
		{/each}
	</Card.Root>
</div>
