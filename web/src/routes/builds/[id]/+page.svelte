<script lang="ts">
	import Metrics from '#lib/components/app/Metrics.svelte';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { Badge } from '#lib/components/ui/badge/index.js';
	import { Table } from '#lib/components/ui/table/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import ScoreBreakdown from '#lib/components/app/ScoreBreakdown.svelte';
	import Confidence from '#lib/components/app/Confidence.svelte';
	import Facts from '#lib/components/app/Facts.svelte';
	import EventRow from '#lib/components/app/EventRow.svelte';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import FpsBars from '#lib/components/app/FpsBars.svelte';
	import LineChart from '#lib/components/app/LineChart.svelte';
	import PenaltyTag from '#lib/components/app/PenaltyTag.svelte';
	import { reveal, countUp } from '#lib/components/app/motion.js';
	import { isArchive, renderPenalty, ago, date, num, osLabel, vendorLabel, pct, fps, oldReportsText } from '#lib/format.js';
	import ExternalIcon from '@lucide/svelte/icons/external-link';
	import { CHAOS_BUILD, startChaos } from '#lib/chaos.svelte.js';
	import ImageIcon from '@lucide/svelte/icons/image';
	import ActivityIcon from '@lucide/svelte/icons/activity';
	import GaugeIcon from '@lucide/svelte/icons/gauge';
	import type { PageProps } from './$types';
	import type { Benchmark, OtherRun } from '#lib/api.js';
	import { t, i18n } from '#lib/i18n/index.svelte.js';

	let { data }: PageProps = $props();
	const b = $derived(data.build);
	// Our run is PC 1; other testers' runs of the same bench (`detail.otherRuns`) are PC 2, PC 3... Only PC 1 is scored.
	// Each kit run has a Series S and a Series X pass: one is the run itself, the other its `pair` (shown only).
	type Run = Benchmark & { pairRun: Benchmark | null };
	const runs = $derived.by((): Run[] => {
		const base = b.benchmarks[0];
		if (!base) return [];
		const empty = Object.fromEntries(Object.keys(base).map((k) => [k, null])) as unknown as Benchmark;
		const fromFlat = (r: OtherRun, id: number, recordedAt: string): Benchmark => {
			const frames = r.totalFrames ?? null;
			return {
				...empty,
				...r,
				id,
				source: 'other-pc',
				recordedAt: r.recordedAt ?? recordedAt,
				detail: { ...r.detail },
				sample: frames === null ? 'none' : frames >= 1000 ? 'full' : 'small',
				referenceRig: false
			};
		};
		const others = (base.detail?.otherRuns ?? []).map((r, i): Run => ({
			...fromFlat(r, -(i + 1), base.recordedAt),
			pairRun: r.pair ? fromFlat(r.pair, -(i + 1) - 1000, base.recordedAt) : null
		}));
		const pair = base.detail?.pair;
		return [{ ...base, pairRun: pair ? fromFlat(pair, -1000, base.recordedAt) : null }, ...others];
	});
	const isX = (r: Benchmark | null | undefined) => !!r?.consoleProfile?.includes('Series X');
	let pc = $state('0');
	let consoleTab = $state('s');
	const consoleTabs = $derived(runs.some((r) => r.pairRun || isX(r)));
	const pcRun = $derived(runs[Number(pc)] ?? runs[0] ?? null);
	// The selected PC's pass on the selected console; null when that PC has none.
	const bench = $derived.by((): Benchmark | null => {
		const r = pcRun;
		if (!r) return null;
		if (!consoleTabs) return r;
		const want = consoleTab === 'x';
		return isX(r) === want ? r : r.pairRun && isX(r.pairRun) === want ? r.pairRun : null;
	});
	// The RTX 5050 Laptop (8 GB) runs out of video memory on Series X: its Series X passes are shown, never used.
	const lowEndX = $derived(isX(bench) && !!bench?.gpu?.includes('5050'));
	const oldTestRun = $derived(pc !== '0' && !!(runs[Number(pc)] as { oldTest?: boolean } | undefined)?.oldTest);
	let view = $state('overview');
	let imageOpen = $state(false);
	let imageIndex = $state(0);

	const sourceUrl = $derived(b.repo?.webUrl ?? b.repoUrl);
	const sourceLabel = $derived(
		!sourceUrl
			? null
			: isArchive(sourceUrl)
				? t('detail.sourceCode')
				: b.repo?.kind === 'untracked'
					? t('detail.openOn', { host: b.repo.host })
					: b.repo?.host ? t('detail.openSourceOn', { host: b.repo.host }) : t('detail.openSourceWeb')
	);

	const historySeries = $derived([
		{
			name: t('common.activityScore'),
			color: 'var(--chart-1)',
			points: b.history.map((h) => ({ x: new Date(h.recordedAt).getTime(), y: h.derivedScore, label: date(h.recordedAt, true) }))
		},
		{
			name: t('detail.oldScoreSeries'),
			color: 'var(--chart-2)',
			dashed: true,
			points: b.history.map((h) => ({ x: new Date(h.recordedAt).getTime(), y: h.reportedScore, label: date(h.recordedAt, true) }))
		}
	]);

	// Memory over the run: RAM and VRAM where the run logged both (`memoryTimeline`), else VRAM alone
	// (`vramGrowth`, the old bench reports).
	const memChart = $derived.by(() => {
		const t = bench?.detail?.memoryTimeline;
		if (t?.points.length) {
			const points = t.points.map((p) => ({ label: p.label, vram: p.vramGb ?? null, ram: p.ramGb ?? null }));
			return { points, budgetGb: t.budgetGb ?? null, subtitle: t.subtitle, minY: undefined as number | undefined, maxY: undefined as number | undefined };
		}
		const v = bench?.detail?.vramGrowth;
		if (v?.points.length) {
			return { points: v.points.map((p) => ({ label: p.label, vram: p.gb as number | null, ram: null as number | null })), budgetGb: v.budgetGb ?? null, subtitle: v.subtitle, minY: v.minY, maxY: v.maxY };
		}
		return null;
	});
	const memSeries = $derived(
		memChart
			? [
					{ name: t('detail.vramSeries'), color: 'var(--chart-1)', points: memChart.points.map((p, i) => ({ x: i, y: p.vram, label: p.label })) },
					...(memChart.points.some((p) => p.ram !== null)
						? [{ name: t('detail.ramSeries'), color: 'var(--chart-2)', points: memChart.points.map((p, i) => ({ x: i, y: p.ram, label: p.label })) }]
						: [])
				]
			: []
	);
	const memTicks = $derived.by(() => {
		if (!memChart) return [];
		const all = memChart.points.flatMap((p) => [p.vram, p.ram]).filter((v): v is number => v !== null);
		const lo = memChart.minY ?? 0;
		const hi = memChart.maxY ?? Math.ceil(Math.max(...all, memChart.budgetGb ?? 0) + 1);
		const step = (hi - lo) / 4;
		return Array.from({ length: 5 }, (_, i) => Math.round((lo + i * step) * 10) / 10);
	});
	const memPeak = (k: 'vram' | 'ram') => {
		const v = (memChart?.points ?? []).map((p) => p[k]).filter((x): x is number => x !== null);
		return v.length ? Math.max(...v) : null;
	};

	const rt = $derived(bench?.detail?.rayTracing ?? null);
	const mem = $derived(bench?.detail?.memory ?? null);
	const rtCost = $derived(
		rt?.onFps && rt?.offFps ? t('detail.rtCostValue', { pct: Math.round((1 - rt.onFps / rt.offFps) * 100) }) : null
	);
	/** "12 MB" from a number or numeric string; undefined hides the row in `Facts`. */
	const mb = (v: number | string | undefined) => (v === undefined || v === '' ? undefined : t('common.mb', { value: num(Number(v)) }));
	const pair = (on: number | undefined, off: number | undefined, unit: string) => {
		const d = unit === 'ms' ? 1 : 0;
		return on === undefined && off === undefined ? undefined : `${num(on, d)} / ${num(off, d)} ${unit}`;
	};

	const sourceNames = ['buildwatch-import', 'editor', 'benchmark'];
	const rigLine = $derived(
		bench ? [bench.gpu, bench.cpu, bench.ram].filter(Boolean).join(' · ') : ''
	);
</script>

<svelte:head><title>{b.name} · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
		<PageHeader eyebrow={t('detail.eyebrow', { author: b.author })} title={b.name}>
			{#if b.removedAt}
				<p class="m-0">{t('detail.retiredOn', { date: date(b.removedAt) })} {oldReportsText(b.removedNote)}</p>
			{:else}
				<p class="m-0"><Metrics text={b.summary} /></p>
			{/if}
			{#if renderPenalty(b.renderRes)}
				<PenaltyTag text={renderPenalty(b.renderRes) ?? ''} wrap class="text-[13px]" />
			{/if}
			{#snippet actions()}
				{#if sourceUrl}
					<Button href={sourceUrl} target="_blank" rel="noopener noreferrer" variant="secondary">
						<ExternalIcon strokeWidth={1.8} />{sourceLabel}
					</Button>
				{:else if b.id === CHAOS_BUILD}
					<!-- Easter egg: Whiplash has no public source; this switches on chaos mode (#lib/chaos.svelte.ts). -->
					<Button variant="secondary" onclick={startChaos}><ExternalIcon strokeWidth={1.8} />{t('detail.sourceCode')}</Button>
				{/if}
				<Button href="/compare?a={b.id}">{t('detail.compareWith')}</Button>
			{/snippet}
		</PageHeader>

		<div class="flex flex-wrap justify-center gap-1.5" data-reveal>
			<Badge variant="tag">{vendorLabel(b.vendors)}</Badge>
			<Badge variant="tag">{osLabel(b.os)}</Badge>
			<Badge variant="tag">{b.status ?? t('common.unknown')}</Badge>
			<Badge variant={b.verified ? 'tag-1' : 'tag-2'}>{t(b.verified ? 'common.verifiedByTester' : 'detail.estimatedNotTested')}</Badge>
			{#if bench}<Badge variant="tag">{t('detail.benchmarked')}</Badge>{/if}
			{#if b.lowEnd}<Badge variant="tag">{t('detail.lowEndRank', { rank: b.lowEnd.rank ?? '' })}</Badge>{/if}
		</div>

		<Tabs.Root bind:value={view} class="gap-[18px]">
			<div class="flex justify-center" data-reveal>
				<Tabs.List class="mx-auto">
					<Tabs.Trigger value="overview">{t('detail.tabOverview')}</Tabs.Trigger>
					<Tabs.Trigger value="benchmark">{t('detail.tabBenchmark')}</Tabs.Trigger>
					<Tabs.Trigger value="history">{t('detail.tabHistory')} <span class="text-text-3">{b.history.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="activity">{t('detail.tabActivity')} <span class="text-text-3">{b.events.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="images">{t('detail.tabImages')} <span class="text-text-3">{b.images.length}</span></Tabs.Trigger>
				</Tabs.List>
			</div>

			<!-- Overview -->
			<Tabs.Content value="overview" class="grid grid-cols-1 gap-[18px] xl:grid-cols-[minmax(0,5fr)_minmax(0,6fr)]">
				<Card.Root data-reveal>
					<p class="type-eyebrow">{t('common.activityScore')}</p>
					<div class="flex items-end gap-3">
						<p class="type-number m-0" use:countUp={b.score?.value ?? null}>{b.score?.value ?? '–'}</p>
						<p class="m-0 pb-1 text-text-2">{t('detail.outOf100')}</p>
					</div>
					<div class="flex flex-wrap items-center gap-x-3 gap-y-1 text-[13px] text-text-2">
						<Confidence score={b.score} />
						<span>·</span>
						<span>{t('detail.hadScore', { score: b.reportedScore ?? t('detail.noScoreLower') })}</span>
						{#if b.rank}<span>· {t('build.rank', { rank: b.rank })}</span>{/if}
					</div>
					{#if b.score}
						<ScoreBreakdown score={b.score} />
					{/if}
					<a href="/method" class="mt-auto font-semibold text-signal-hi">{t('detail.howMeasured')}</a>
				</Card.Root>

				<div class="flex min-w-0 flex-col gap-[18px]">
					<Card.Root data-reveal>
						<Card.Title>{t('detail.about')}</Card.Title>
						<p class="m-0 whitespace-pre-line text-text-2"><Metrics text={b.details || b.summary} /></p>
						<p class="m-0 text-[12px] text-text-3">{t('detail.importedNote', { date: date(b.updatedAt) })}</p>
					</Card.Root>
					{#if b.pros.length || b.cons.length}
						<div class="grid grid-cols-1 gap-[18px] lg:grid-cols-2">
							<Card.Root data-reveal>
								<Card.Title>{t('detail.works')}</Card.Title>
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
									{#each b.pros as p, i (i)}<li><Metrics text={p} /></li>{/each}
								</ul>
								{#if !b.pros.length}<p class="m-0 text-text-3">{t('detail.nothingListed')}</p>{/if}
							</Card.Root>
							<Card.Root data-reveal>
								<Card.Title>{t('detail.blocking')}</Card.Title>
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
									{#each b.cons as c, i (i)}<li><Metrics text={c} /></li>{/each}
								</ul>
								{#if !b.cons.length}<p class="m-0 text-text-3">{t('detail.nothingListed')}</p>{/if}
							</Card.Root>
						</div>
					{/if}
					{#if b.fair}
						<Card.Root data-reveal>
							<Card.Title>{t('detail.fairTitle')}</Card.Title>
							{#if b.fair.basis}<p class="m-0 text-text-2">{t('detail.fairBasis', { basis: b.fair.basis })}</p>{/if}
							<p class="m-0 text-[13px] font-semibold text-text-2">{t('detail.fairPointsTitle')}</p>
							{#if b.fair.points?.length}
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
									{#each b.fair.points as item, i (i)}<li>{item}</li>{/each}
								</ul>
							{:else}
								<p class="m-0 text-text-3">{t('detail.fairNone')}</p>
							{/if}
							{#if b.fair.adjustments?.length}
								<p class="m-0 text-[13px] font-semibold text-text-2">{t('detail.fairAdjustTitle')}</p>
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
									{#each b.fair.adjustments as item, i (i)}<li>{item}</li>{/each}
								</ul>
							{/if}
						</Card.Root>
					{/if}
				</div>

				<section class="flex flex-col gap-[18px] pt-6 xl:col-span-2" aria-labelledby="glance-title">
					<div class="mx-auto flex w-full max-w-[62ch] flex-col items-center [overflow-wrap:anywhere] gap-1.5 text-center" data-reveal>
						<h2 id="glance-title" class="type-section m-0">{t('detail.glance')}</h2>
						<p class="m-0 text-[14px] text-text-2">{t('detail.glanceIntro')}</p>
					</div>
					<div class="grid grid-cols-1 items-start gap-[18px] lg:grid-cols-2">
						<Card.Root data-reveal>
							<Card.Title>{t('detail.facts')}</Card.Title>
							<Facts
			items={[
				[t('common.activityScore'), b.score?.value ?? null],
				[t('detail.fact.measuredWeight'), b.score ? pct(b.score.coverage * 100) : null],
				[t('common.oldScore'), b.reportedScore],
				[t('detail.fact.status'), b.status],
				[t('detail.fact.tested'), t(b.verified ? 'common.verified' : 'common.estimated')],
				[t('detail.fact.vendor'), vendorLabel(b.vendors)],
				[t('detail.fact.system'), osLabel(b.os)],
				[t('detail.fact.avgFps'), b.benchmark?.avgFps ?? b.metrics?.fps ?? null],
				[t('detail.fact.stability'), b.metrics?.stability !== null && b.metrics?.stability !== undefined ? t('common.percent', { value: b.metrics.stability }) : null],
				[t('detail.fact.graphics'), b.metrics?.graphics !== null && b.metrics?.graphics !== undefined ? t('common.percent', { value: b.metrics.graphics }) : null],
				[t('detail.fact.story'), b.metrics?.story !== null && b.metrics?.story !== undefined ? t('common.percent', { value: b.metrics.story }) : null],
				[t('detail.fact.firstRecorded'), date(b.createdAt)],
				[t('detail.fact.lastChanged'), date(b.updatedAt)]
			]}
		/>
						</Card.Root>
						<Card.Root data-reveal>
							<Card.Title>{t('detail.source')}</Card.Title>
							<Facts
			items={[
				[t('detail.fact.host'), b.repoHost ?? t('detail.fact.private')],
				[t('detail.fact.tracking'), t(!b.repo || b.repo.kind === 'untracked' ? 'detail.fact.notPossible' : b.repo.kind === 'github' ? 'detail.fact.githubApi' : 'detail.fact.giteaApi')],
				[t('detail.fact.lastActivity'), b.repo?.lastEventAt ? ago(b.repo.lastEventAt) : '–'],
				[t('detail.fact.lastChecked'), b.repo?.lastCheckedAt ? ago(b.repo.lastCheckedAt) : '–']
			]}
		/>
						</Card.Root>
					</div>
				</section>
			</Tabs.Content>

			<!-- Benchmark -->
			<Tabs.Content value="benchmark" class="flex flex-col gap-[18px]">
				{#if consoleTabs}
					<Tabs.Root bind:value={consoleTab} class="items-center gap-1.5" data-reveal>
						<Tabs.List aria-label={t('detail.consoleSwitch')}>
							<Tabs.Trigger value="s">{t('detail.seriesS')}</Tabs.Trigger>
							<Tabs.Trigger value="x">{t('detail.seriesX')}</Tabs.Trigger>
						</Tabs.List>
					</Tabs.Root>
				{/if}
				{#if consoleTabs && runs.length > 1 && !bench}
					<Tabs.Root bind:value={pc} class="items-center gap-1.5" data-reveal>
						<Tabs.List aria-label={t('detail.pcSwitch')}>
							{#each runs as r, i (r.id)}
								<Tabs.Trigger value={String(i)} title={r.gpu ?? undefined}>{t('detail.pcN', { n: i + 1 })}</Tabs.Trigger>
							{/each}
						</Tabs.List>
					</Tabs.Root>
				{/if}
				{#if consoleTabs && pcRun && !bench}
					<Card.Root data-reveal>
						<p class="m-0 text-[13px] text-text-2">{t(consoleTab === 'x' ? 'detail.noSeriesXPass' : 'detail.noSeriesSPass')}</p>
					</Card.Root>
				{/if}
				{#if bench}
					{#if runs.length > 1}
						<Tabs.Root bind:value={pc} class="items-center gap-1.5" data-reveal>
							<Tabs.List aria-label={t('detail.pcSwitch')}>
								{#each runs as r, i (r.id)}
									<Tabs.Trigger value={String(i)} title={r.gpu ?? undefined}>{t('detail.pcN', { n: i + 1 })}</Tabs.Trigger>
								{/each}
							</Tabs.List>
							<p class="m-0 text-[12px] text-text-3">{t(oldTestRun ? 'detail.pcOldTest' : 'detail.pcRun')}</p>
						</Tabs.Root>
					{/if}
					{#if lowEndX}
						<div data-reveal><PenaltyTag text={t('detail.lowEndSeriesX')} wrap /></div>
					{/if}
					<Card.Root data-reveal>
						<Card.Header>
							<Card.Title>{bench.title ?? t('detail.benchmark')}</Card.Title>
							{#if bench.verdict}<span class="text-[13px] text-text-2">{t('detail.verdict', { verdict: bench.verdict })}</span>{/if}
						</Card.Header>
						<p class="m-0 text-[13px] text-text-2">
							{rigLine || t('detail.rigNotRecorded')}
						</p>
						<p class="m-0 text-[12px] text-text-3">
							{bench.sample === 'full'
								? t('detail.fullLog', { count: bench.totalFrames ?? 0, frames: num(bench.totalFrames) })
								: bench.sample === 'small'
									? t('detail.smallSample', { count: bench.totalFrames ?? 0, frames: num(bench.totalFrames) })
									: t('detail.noLog')}
							{t('detail.pcRecorded', { date: date(bench.recordedAt) })}
						</p>
					</Card.Root>
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal>
							<Card.Title>{t('detail.frameRate')}</Card.Title>
							<FpsBars
								target={bench.targetFps ?? 30}
								rows={[
									{ label: t('detail.average'), value: bench.avgFps },
									{ label: t('detail.median'), value: bench.medianFps },
									{ label: t('detail.low1'), value: bench.low1Fps },
									{ label: t('detail.low01'), value: bench.low01Fps },
									{ label: t('detail.lowest'), value: bench.minFps },
									{ label: t('detail.highest'), value: bench.maxFps }
								].filter((r) => r.value !== null)}
							/>
							{#if bench.detail?.performance?.footerLeft || bench.duration}
								<p class="m-0 text-[12px] text-text-3">{[bench.detail?.performance?.footerLeft, bench.duration].filter(Boolean).join(' · ')}</p>
							{/if}
						</Card.Root>
						<Card.Root data-reveal>
							<Card.Title>{t('detail.frameTimes')}</Card.Title>
							<Facts
								items={[
									[t('detail.medianFrame'), bench.medianMs !== null ? t('common.ms', { value: bench.medianMs }) : null],
									[t('detail.p90'), bench.p90Ms !== null ? t('common.ms', { value: bench.p90Ms }) : undefined],
									[t('detail.p95'), bench.p95Ms !== null ? t('common.ms', { value: bench.p95Ms }) : undefined],
									[t('detail.p99'), bench.p99Ms !== null ? t('common.ms', { value: bench.p99Ms }) : undefined],
									[t('detail.over50'), bench.over50Ms !== null && bench.totalFrames ? `${num(bench.over50Ms)} (${Math.round((bench.over50Ms / bench.totalFrames) * 100)}%)` : null],
									[t('detail.over100'), bench.over100Ms !== null ? num(bench.over100Ms) : null],
									[t('detail.longest'), bench.longestMs !== null ? t('common.ms', { value: num(bench.longestMs, 1) }) : null],
									[t('detail.framesLogged'), num(bench.totalFrames)]
								]}
							/>
							{#if bench.detail?.frameTimeSubtitle}<p class="m-0 text-[12px] text-text-3">{bench.detail.frameTimeSubtitle}</p>{/if}
						</Card.Root>
					</div>
					{#if memChart}
						{@const vPeak = memPeak('vram')}
						{@const rPeak = memPeak('ram')}
						<Card.Root data-reveal>
							<Card.Header>
								<Card.Title>{t('detail.memoryRun')}</Card.Title>
								<span class="text-[13px] text-text-2">
									{[
										vPeak !== null ? (memChart.budgetGb ? t('detail.vramPeakOf', { value: vPeak, budget: memChart.budgetGb }) : t('detail.vramPeak', { value: vPeak })) : null,
										rPeak !== null ? t('detail.ramPeak', { value: rPeak }) : null
									]
										.filter(Boolean)
										.join(' · ')}
								</span>
							</Card.Header>
							<LineChart
								series={memSeries}
								yMin={memTicks[0]}
								yMax={memTicks[memTicks.length - 1]}
								yTicks={memTicks}
								yFormat={(v) => t('common.gb', { value: v })}
								xFormat={(i) => memChart.points[i]?.label ?? ''}
								height={220}
								ariaLabel={t('detail.memoryAria', { vram: vPeak ?? t('common.notMeasuredLower'), ram: rPeak ?? t('common.notMeasuredLower') })}
							/>
							{#if memChart.subtitle}<p class="m-0 text-[12px] text-text-3">{memChart.subtitle}</p>{/if}
						</Card.Root>
					{/if}
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal>
							<Card.Title>{t('detail.settings')}</Card.Title>
							<Facts
								items={[
									[t('detail.setting.console'), bench.consoleProfile],
									[t('detail.setting.gpu'), bench.gpu],
									[t('detail.setting.cpu'), bench.cpu ?? undefined],
									[t('detail.setting.memory'), bench.ram ?? undefined],
									[t('detail.setting.resolution'), bench.resolution],
									[t('detail.setting.upscaling'), bench.upscaling ?? undefined],
									[t('detail.setting.frameGen'), bench.frameGen],
									[t('detail.setting.rt'), bench.rayTracing ?? undefined]
								]}
							/>
						</Card.Root>
						{#if bench.note}
							<Card.Root data-reveal>
								<Card.Title>{t('detail.notes')}</Card.Title>
								<p class="m-0 text-text-2">{bench.note}</p>
							</Card.Root>
						{/if}
					</div>
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal>
							<Card.Header>
								<Card.Title>{t('detail.rt')}</Card.Title>
								{#if rt?.mode}<span class="text-[13px] text-text-2">{rt.mode}</span>{/if}
							</Card.Header>
							{#if rt}
								<Facts
									items={[
										[t('detail.rtOn'), rt.onFps !== undefined ? fps(rt.onFps) : null],
										[t('detail.rtOff'), rt.offFps !== undefined ? fps(rt.offFps) : null],
										[t('detail.rtCost'), rtCost],
										[t('detail.rtMedian'), pair(rt.onMedianMs, rt.offMedianMs, 'ms')],
										[t('detail.rtP99'), pair(rt.onP99Ms, rt.offP99Ms, 'ms')],
										[t('detail.rtVram'), pair(rt.onVramMb, rt.offVramMb, 'MB')]
									]}
								/>
								{#if rt.note}<p class="m-0 text-[12px] text-text-3">{rt.note}</p>{/if}
							{:else}
								<p class="m-0 text-[13px] text-text-3">
									{t('detail.rtNone', { setting: bench.rayTracing ?? t('detail.notRecorded') })}
								</p>
							{/if}
						</Card.Root>
						<Card.Root data-reveal>
							<Card.Title>{t('detail.memoryUse')}</Card.Title>
							{#if mem}
								<Facts
									items={[
										[t('detail.mem.peakVram'), mb(mem.peakVramMb)],
										[t('detail.mem.avgVram'), mb(mem.avgVramMb)],
										[t('detail.mem.budgetVram'), mb(mem.budgetVramMb)],
										[t('detail.mem.peakRam'), mb(mem.peakRamMb)],
										[t('detail.mem.avgRam'), mb(mem.avgRamMb)],
										[t('detail.mem.private'), mb(mem.privateRamMb)],
										[t('detail.mem.commit'), mb(mem.commitPeakMb)],
										[t('detail.mem.minFree'), mb(mem.minFreeRamMb)]
									]}
								/>
								{#if mem.note}<p class="m-0 text-[12px] text-text-3">{mem.note}</p>{/if}
							{:else}
								<p class="m-0 text-[13px] text-text-3">{t('detail.notMeasuredRun')}</p>
							{/if}
						</Card.Root>
					</div>
				{:else if !pcRun}
					<EmptyState
						title={t('detail.noBenchmark')}
						body={t('detail.noBenchmarkBody', { fps: fps(b.metrics?.fps) })}
					>
						{#snippet icon()}<GaugeIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
					</EmptyState>
				{/if}
				<Card.Root data-reveal>
					<Card.Title>{t('detail.defaultConfigTitle')}</Card.Title>
					<p class="m-0 text-[13px] text-text-3">
						{t('detail.defaultConfigIntro')} <a href="/method#bench-config" class="font-semibold text-signal-hi">{t('detail.benchConfigLink')}</a>
					</p>
					{#if b.fair?.defaultConfig?.length}
						<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
							{#each b.fair.defaultConfig as item, i (i)}<li>{item}</li>{/each}
						</ul>
					{:else}
						<p class="m-0 text-[13px] text-text-3">{t('detail.defaultConfigNone')}</p>
					{/if}
				</Card.Root>
			</Tabs.Content>

			<!-- History -->
			<Tabs.Content value="history" class="flex flex-col gap-[18px]">
				<Card.Root data-reveal>
					<Card.Header>
						<Card.Title>{t('detail.scoreOverTime')}</Card.Title>
						<span class="text-[13px] text-text-2">{t('detail.historyCount', { count: b.history.length, date: date(b.history[0]?.recordedAt) })}</span>
					</Card.Header>
					{#if b.history.length > 1}
						<LineChart
							series={historySeries}
							stepped
							xFormat={(x) => new Date(x).toLocaleDateString(i18n.intl, { day: 'numeric', month: 'short' })}
							ariaLabel={t('detail.historyAria', { name: b.name })}
						/>
					{:else}
						<p class="m-0 text-text-3">{t('detail.oneRecord')}</p>
					{/if}
					<p class="m-0 text-[12px] text-text-3">{t('detail.everyChangeKept')}</p>
				</Card.Root>
				<Card.Root class="p-2 phone:p-3" data-reveal>
					<Table>
						<thead>
							<tr>
								<th>{t('detail.col.when')}</th>
								<th class="num">{t('detail.col.score')}</th>
								<th class="num">{t('detail.col.old')}</th>
								<th>{t('detail.col.status')}</th>
								<th class="num">{t('detail.col.fps')}</th>
								<th class="num">{t('detail.col.stability')}</th>
								<th class="num">{t('detail.col.graphics')}</th>
								<th class="num">{t('detail.col.story')}</th>
								<th>{t('detail.col.source')}</th>
							</tr>
						</thead>
						<tbody>
							{#each [...b.history].reverse() as h (h.id)}
								<tr>
									<td class="whitespace-nowrap">{date(h.recordedAt, true)}</td>
									<td class="num font-semibold">{h.derivedScore ?? '–'}</td>
									<td class="num text-text-2">{h.reportedScore ?? '–'}</td>
									<td class="whitespace-nowrap">{h.status} · {t(h.verified ? 'common.verified' : 'common.estimated')}</td>
									<td class="num">{h.fps ?? '–'}</td>
									<td class="num">{h.stability ?? '–'}</td>
									<td class="num">{h.graphics ?? '–'}</td>
									<td class="num">{h.story ?? '–'}</td>
									<td class="text-[12px] text-text-3" title={oldReportsText(h.reason)}>
										{sourceNames.includes(h.source) ? t(`detail.sourceName.${h.source}`) : h.source}{#if h.editor} · {h.editor}{/if}
									</td>
								</tr>
							{/each}
						</tbody>
					</Table>
				</Card.Root>
			</Tabs.Content>

			<!-- Activity -->
			<Tabs.Content value="activity" class="flex flex-col gap-[18px]">
				{#if !b.repoDetail || b.repoDetail.kind === 'untracked'}
					<EmptyState
						title={t('detail.untracked')}
						body={b.repoDetail?.untrackedReason ?? t('detail.untrackedBody')}
					>
						{#snippet icon()}<ActivityIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
					</EmptyState>
				{:else}
					<div class="grid grid-cols-2 gap-[18px] lg:grid-cols-4">
						{#each [['stars', b.repo?.stars], ['forks', b.repo?.forks], ['changesWeek', b.repo?.eventsLast7d], ['lastPush', null]] as [label, v] (label)}
							<Card.Root data-reveal>
								<p class="type-eyebrow">{t(`detail.${label}`)}</p>
								{#if label === 'lastPush'}
									<p class="type-tile-title m-0">{b.repo?.pushedAt ? ago(b.repo.pushedAt) : t('detail.notSeenYet')}</p>
								{:else}
									<p class="type-number m-0 mt-1">{v ?? '–'}</p>
								{/if}
							</Card.Root>
						{/each}
					</div>
					<Card.Root data-reveal>
						<Card.Header>
							<Card.Title>{t('detail.eventsTitle')}</Card.Title>
							<span class="text-[13px] text-text-2">{b.repoDetail.host}/{b.repoDetail.owner}/{b.repoDetail.name}</span>
						</Card.Header>
						{#if b.repoDetail.unavailableStatus}
							<p class="m-0 text-danger-hi">{t(b.repoDetail.unavailableStatus === 404 ? 'detail.repoNotFound' : 'detail.repoLegal', { date: date(b.repoDetail.lastCheckedAt, true) })}</p>
						{/if}
						{#if b.events.length}
							<div class="-mx-2.5 flex flex-col gap-1">
								{#each b.events as e (e.id)}<EventRow event={e} showBuild={false} />{/each}
							</div>
						{:else}
							<p class="m-0 text-text-3">{t(b.repoDetail.lastOkAt ? 'detail.noEvents' : 'detail.waitingSync')}</p>
						{/if}
						<p class="m-0 text-[12px] text-text-3">
							{b.repoDetail.lastError
								? t('detail.checkedError', { ago: ago(b.repoDetail.lastCheckedAt), error: b.repoDetail.lastError })
								: t('detail.checked', { ago: ago(b.repoDetail.lastCheckedAt) })}
						</p>
					</Card.Root>
				{/if}
			</Tabs.Content>

			<!-- Images -->
			<Tabs.Content value="images">
				{#if b.images.length}
					<div class="grid grid-cols-2 gap-3 md:grid-cols-3 xl:grid-cols-4">
						{#each b.images as img, i (i)}
							<button
								class="group flex flex-col gap-1.5 text-left"
								onclick={() => {
									imageIndex = i;
									imageOpen = true;
								}}
							>
								<img src={img.url} alt={img.caption ?? t('detail.screenshotAlt', { name: b.name, n: i + 1 })} loading="lazy" class="aspect-video w-full rounded-md border border-line bg-sunken object-cover transition-colors group-hover:border-line-strong" />
								<span class="line-clamp-2 text-[12px] text-text-3">{img.caption}</span>
							</button>
						{/each}
					</div>
				{:else}
					<EmptyState title={t('detail.noScreenshots')} body={t('detail.noScreenshotsBody')}>
						{#snippet icon()}<ImageIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
					</EmptyState>
				{/if}
			</Tabs.Content>
		</Tabs.Root>
</div>

<Dialog.Root bind:open={imageOpen}>
	<Dialog.Content size="wide">
		<Dialog.Header>
			<Dialog.Title>{t('detail.imageTitle', { name: b.name, n: imageIndex + 1, total: b.images.length })}</Dialog.Title>
		</Dialog.Header>
		<div class="flex flex-col gap-3 overflow-auto p-5">
			<img src={b.images[imageIndex]?.url} alt={b.images[imageIndex]?.caption ?? ''} class="max-h-[65vh] w-full rounded-md object-contain" />
			<p class="m-0 text-[13px] text-text-2">{b.images[imageIndex]?.caption}</p>
		</div>
		<Dialog.Footer>
			<Button variant="ghost" disabled={imageIndex === 0} onclick={() => imageIndex--}>{t('common.previous')}</Button>
			<Button variant="secondary" disabled={imageIndex >= b.images.length - 1} onclick={() => imageIndex++}>{t('common.next')}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
