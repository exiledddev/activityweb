<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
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
	import { isArchive, renderNote, ago, date, num, osLabel, vendorLabel, pct, fps, oldReportsText } from '#lib/format.js';
	import { CHAOS_BUILD, startChaos } from '#lib/chaos.svelte.js';
	import type { PageProps } from './$types';
	import type { Benchmark, Gate, OtherRun } from '#lib/api.js';
	import { t, i18n } from '#lib/i18n/index.svelte.js';

	let { data }: PageProps = $props();
	const b = $derived(data.build);
	// The integrity check, by the gate rules v4 where there is a verdict, else the older 4 gates: a red tag when a gate
	// failed or the build was rejected.
	const v4 = $derived(b.fair?.integrity?.v4 ?? null);
	const GATES = $derived<Gate[]>(v4 ? ['g0', 'g1', 'g2', 'g3', 'g4', 'g5', 'g6'] : ['g1', 'g2', 'g3', 'g4']);
	const integ = $derived(v4 ? { ...v4, gates: v4.gates as Partial<Record<Gate, 'pass' | 'fail' | 'hold' | 'unverified'>> } : b.fair?.integrity ? { ...b.fair.integrity, gates: b.fair.integrity.gates as Partial<Record<Gate, 'pass' | 'fail' | 'hold' | 'unverified'>> } : null);
	const failedGates = $derived(integ ? GATES.filter((g) => integ.gates[g] === 'fail').map((g) => g.toUpperCase()) : []);
	const integrityRed = $derived(!!integ && (failedGates.length > 0 || integ.overall === 'reject'));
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
	// Testers' Series X runs from the bot have ray tracing on (server/src/bot_publish.rs); every other fair run has it at its lowest.
	// Freecam flights (since 29 Dec 2026) are named in the title, as in server/src/api.rs `freecam()`.
	const freecamRun = $derived(!!bench?.title?.includes('Freecam flight'));
	const rtOnRun = $derived(!!bench?.rayTracing?.startsWith('On (the console'));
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
			{#if renderNote(b.renderRes)}
				{@const note = renderNote(b.renderRes)}
				<PenaltyTag text={note?.text ?? ''} tone={note?.tone} wrap class="text-[13px]" />
			{/if}
			{#snippet actions()}
				{#if sourceUrl}
					<Button href={sourceUrl} target="_blank" rel="noopener noreferrer" variant="secondary" icon="open_in_new">{sourceLabel}
					</Button>
				{:else if b.id === CHAOS_BUILD}
					<!-- Easter egg: Whiplash has no public source; this switches on chaos mode (#lib/chaos.svelte.ts). -->
					<Button variant="secondary" onclick={startChaos} icon="open_in_new">{t('detail.sourceCode')}</Button>
				{/if}
				<Button href="/compare?a={b.id}" icon="balance">{t('detail.compareWith')}</Button>
			{/snippet}
		</PageHeader>

		<div class="flex flex-wrap justify-center gap-1.5" data-reveal>
			<Badge variant="tag">{vendorLabel(b.vendors)}</Badge>
			<Badge variant="tag">{osLabel(b.os)}</Badge>
			<Badge variant="tag">{b.status ?? t('common.unknown')}</Badge>
			<Badge variant={b.verified ? 'tag-1' : 'tag-2'}>{t(b.verified ? 'common.verifiedByTester' : b.oldTestScore != null ? 'common.notRetested' : 'detail.estimatedNotTested')}</Badge>
			{#if integrityRed}
				<Badge variant="tag-danger" title={t('detail.integrityTagHint')}>{failedGates.length ? t('detail.integrityFailed', { gates: failedGates.join(', ') }) : t('detail.integrityRejected')}</Badge>
			{:else if integ?.overall === 'pass'}
				<Badge variant="tag-1">{t(v4 ? 'detail.integrityPassedV4' : 'detail.integrityPassed')}</Badge>
			{/if}
			{#if bench}<Badge variant="tag">{t('detail.benchmarked')}</Badge>{/if}
			{#if b.lowEnd}<Badge variant="tag">{t('detail.lowEndRank', { rank: b.lowEnd.rank ?? '' })}</Badge>{/if}
		</div>

		<Tabs.Root bind:value={view} class="gap-[18px]">
			<div class="flex justify-center" data-reveal>
				<Tabs.List class="mx-auto">
					<Tabs.Trigger value="overview" class="group max-phone:!px-3" aria-label={t('detail.tabOverview')}><Icon name="dashboard" /><span class="hidden group-data-[state=active]:inline lg:inline">{t('detail.tabOverview')}</span></Tabs.Trigger>
					<Tabs.Trigger value="benchmark" class="group max-phone:!px-3" aria-label={t('detail.tabBenchmark')}><Icon name="speed" /><span class="hidden group-data-[state=active]:inline lg:inline">{t('detail.tabBenchmark')}</span></Tabs.Trigger>
					<Tabs.Trigger value="history" class="group max-phone:!px-3" aria-label={t('detail.tabHistory')}><Icon name="history" /><span class="hidden group-data-[state=active]:inline lg:inline">{t('detail.tabHistory')}</span> <span class="f5-badge hidden lg:inline-flex">{b.history.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="activity" class="group max-phone:!px-3" aria-label={t('detail.tabActivity')}><Icon name="timeline" /><span class="hidden group-data-[state=active]:inline lg:inline">{t('detail.tabActivity')}</span> <span class="f5-badge hidden lg:inline-flex">{b.events.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="images" class="group max-phone:!px-3" aria-label={t('detail.tabImages')}><Icon name="image" /><span class="hidden group-data-[state=active]:inline lg:inline">{t('detail.tabImages')}</span> <span class="f5-badge hidden lg:inline-flex">{b.images.length}</span></Tabs.Trigger>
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
						{#if b.oldTestScore != null}<span>· {t('detail.oldTestScore', { score: b.oldTestScore })}</span>{/if}
						{#if b.rank}<span>· {t('build.rank', { rank: b.rank })}</span>{/if}
					</div>
					{#if b.score?.parts.length}
						<ScoreBreakdown score={b.score} />
					{/if}
					<a href="/method" class="mt-auto font-semibold text-signal-hi">{t('detail.howMeasured')}</a>
				</Card.Root>

				<div class="flex min-w-0 flex-col gap-[18px]">
					<Card.Root data-reveal title={t('detail.about')}>
						<p class="m-0 whitespace-pre-line text-text-2"><Metrics text={b.details || b.summary} /></p>
						{#if b.history.some((h) => h.source === 'buildwatch-import')}
							<p class="m-0 font-ui text-[13px] text-text-3">{t('detail.importedNote', { date: date(b.updatedAt) })}</p>
						{/if}
					</Card.Root>
					{#if b.pros.length || b.cons.length}
						<div class="grid grid-cols-1 gap-[18px] lg:grid-cols-2">
							<Card.Root data-reveal title={t('detail.works')}>
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
									{#each b.pros as p, i (i)}<li><Metrics text={p} /></li>{/each}
								</ul>
								{#if !b.pros.length}<p class="m-0 text-text-3">{t('detail.nothingListed')}</p>{/if}
							</Card.Root>
							<Card.Root data-reveal title={t('detail.blocking')}>
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
									{#each b.cons as c, i (i)}<li><Metrics text={c} /></li>{/each}
								</ul>
								{#if !b.cons.length}<p class="m-0 text-text-3">{t('detail.nothingListed')}</p>{/if}
							</Card.Root>
						</div>
					{/if}
					{#if b.fair}
						<Card.Root data-reveal title={t('detail.fairTitle')}>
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
					{#if integ}
						<Card.Root data-reveal title={t(v4 ? 'detail.integrityTitleV4' : 'detail.integrityTitle')}>
							<p class="m-0 text-text-2">
								{integ.version ? t('detail.integrityVersion', { version: integ.version }) : ''}
								{#if integ.checkedBy}{t('detail.integrityCheckedBy', { by: integ.checkedBy })}{/if}
							</p>
							<ul class="m-0 flex list-none flex-col gap-1.5 p-0 text-text-2">
								{#each GATES as g (g)}
									{@const r = integ.gates[g] ?? 'open'}
									<li class="flex items-center justify-between gap-3">
										<span>{t(`detail.gate.${g}`)}</span>
										<Badge variant={r === 'fail' ? 'tag-danger' : r === 'pass' ? 'tag-1' : 'tag-2'}>{t(`detail.gateResult.${r}`)}</Badge>
									</li>
								{/each}
							</ul>
							{#if integ.notes?.length}
								<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-3">
									{#each integ.notes as item, i (i)}<li>{item}</li>{/each}
								</ul>
							{/if}
							<p class="m-0 text-[13px] text-text-3">{t(v4 ? 'detail.integrityRuleV4' : 'detail.integrityRule')}</p>
						</Card.Root>
					{/if}
				</div>

				<section class="flex flex-col gap-[18px] pt-6 xl:col-span-2" aria-labelledby="glance-title">
					<div class="mx-auto flex w-full max-w-[62ch] flex-col items-center [overflow-wrap:anywhere] gap-1.5 text-center" data-reveal>
						<h2 id="glance-title" class="type-section m-0">{t('detail.glance')}</h2>
						<p class="m-0 text-[14px] text-text-2">{t('detail.glanceIntro')}</p>
					</div>
					<div class="grid grid-cols-1 items-start gap-[18px] lg:grid-cols-2">
						<Card.Root data-reveal title={t('detail.facts')}>
							<Facts
			items={[
				[t('common.activityScore'), b.score?.value ?? null],
				[t('detail.fact.measuredWeight'), b.score ? pct(b.score.coverage * 100) : null],
				[t('common.oldScore'), b.reportedScore],
				[t('detail.fact.status'), b.status],
				[t('detail.fact.tested'), t(b.verified ? 'common.verified' : b.oldTestScore != null ? 'common.notRetested' : 'common.estimated')],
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
						<Card.Root data-reveal title={t('detail.source')}>
							<Facts
			items={[
				[t('detail.fact.host'), b.repoHost ?? t('detail.fact.private')],
				[t('detail.fact.tracking'), t(!b.repo || b.repo.kind === 'untracked' ? 'detail.fact.notPossible' : b.repo.kind === 'github' ? 'detail.fact.githubApi' : b.repo.kind === 'gitlab' ? 'detail.fact.gitlabApi' : 'detail.fact.giteaApi')],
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
							<p class="m-0 font-ui text-[13px] text-text-3">{t(oldTestRun ? 'detail.pcOldTest' : freecamRun ? 'detail.pcRunFreecam' : rtOnRun ? 'detail.pcRunRtOn' : 'detail.pcRun')}</p>
						</Tabs.Root>
					{/if}
					{#if lowEndX}
						<div data-reveal><PenaltyTag text={t('detail.lowEndSeriesX')} wrap /></div>
					{/if}
					<Card.Root data-reveal title={bench.title ?? t('detail.benchmark')} subtitle={bench.verdict ? t('detail.verdict', { verdict: bench.verdict }) : undefined}>
						<p class="m-0 text-[13px] text-text-2">
							{rigLine || t('detail.rigNotRecorded')}
						</p>
						<p class="m-0 font-ui text-[13px] text-text-3">
							{bench.sample === 'full'
								? t('detail.fullLog', { count: bench.totalFrames ?? 0, frames: num(bench.totalFrames) })
								: bench.sample === 'small'
									? t('detail.smallSample', { count: bench.totalFrames ?? 0, frames: num(bench.totalFrames) })
									: t('detail.noLog')}
							{t('detail.pcRecorded', { date: date(bench.recordedAt) })}
						</p>
					</Card.Root>
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal title={t('detail.frameRate')}>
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
								<p class="m-0 font-ui text-[13px] text-text-3">{[bench.detail?.performance?.footerLeft, bench.duration].filter(Boolean).join(' · ')}</p>
							{/if}
						</Card.Root>
						<Card.Root data-reveal title={t('detail.frameTimes')}>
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
							{#if bench.detail?.frameTimeSubtitle}<p class="m-0 font-ui text-[13px] text-text-3">{bench.detail.frameTimeSubtitle}</p>{/if}
						</Card.Root>
					</div>
					{#if memChart}
						{@const vPeak = memPeak('vram')}
						{@const rPeak = memPeak('ram')}
						<Card.Root data-reveal title={t('detail.memoryRun')} subtitle={[
										vPeak !== null ? (memChart.budgetGb ? t('detail.vramPeakOf', { value: vPeak, budget: memChart.budgetGb }) : t('detail.vramPeak', { value: vPeak })) : null,
										rPeak !== null ? t('detail.ramPeak', { value: rPeak }) : null
									]
										.filter(Boolean)
										.join(' · ')}>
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
							{#if memChart.subtitle}<p class="m-0 font-ui text-[13px] text-text-3">{memChart.subtitle}</p>{/if}
						</Card.Root>
					{/if}
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal title={t('detail.settings')}>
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
							<Card.Root data-reveal title={t('detail.notes')}>
								<p class="m-0 text-text-2">{bench.note}</p>
							</Card.Root>
						{/if}
					</div>
					<div class="grid grid-cols-1 gap-[18px] xl:grid-cols-2">
						<Card.Root data-reveal title={t('detail.rt')} subtitle={rt?.mode ?? undefined}>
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
								{#if rt.note}<p class="m-0 font-ui text-[13px] text-text-3">{rt.note}</p>{/if}
							{:else}
								<p class="m-0 text-[13px] text-text-3">
									{t('detail.rtNone', { setting: bench.rayTracing ?? t('detail.notRecorded') })}
								</p>
							{/if}
						</Card.Root>
						<Card.Root data-reveal title={t('detail.memoryUse')}>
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
								{#if mem.note}<p class="m-0 font-ui text-[13px] text-text-3">{mem.note}</p>{/if}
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
						{#snippet icon()}<Icon name="speed" />{/snippet}
					</EmptyState>
				{/if}
				<Card.Root data-reveal title={t('detail.defaultConfigTitle')}>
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
				<Card.Root data-reveal title={t('detail.scoreOverTime')} subtitle={t('detail.historyCount', { count: b.history.length, date: date(b.history[0]?.recordedAt) })}>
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
					<p class="m-0 font-ui text-[13px] text-text-3">{t('detail.everyChangeKept')}</p>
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
									<td class="whitespace-nowrap">{h.status} · {t(h.verified ? 'common.verified' : 'common.estimated')}{#if h.oldTest} · {t('progress.oldTest')}{/if}</td>
									<td class="num">{h.fps ?? '–'}</td>
									<td class="num">{h.stability ?? '–'}</td>
									<td class="num">{h.graphics ?? '–'}</td>
									<td class="num">{h.story ?? '–'}</td>
									<td class="font-ui text-[13px] text-text-3" title={oldReportsText(h.reason)}>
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
						{#snippet icon()}<Icon name="timeline" />{/snippet}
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
					<Card.Root data-reveal title={t('detail.eventsTitle')} subtitle={`${b.repoDetail.host}/${b.repoDetail.owner}/${b.repoDetail.name}`}>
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
						<p class="m-0 font-ui text-[13px] text-text-3">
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
					<div class="grid grid-cols-1 gap-4 sm:grid-cols-2 md:grid-cols-3 xl:grid-cols-4">
						{#each b.images as img, i (i)}
							<button
								class="f5-widget group text-left transition-colors hover:bg-[var(--f5-surface-2)]"
								onclick={() => {
									imageIndex = i;
									imageOpen = true;
								}}
							>
								<img src={img.url} alt={img.caption ?? t('detail.screenshotAlt', { name: b.name, n: i + 1 })} loading="lazy" class="aspect-video w-full rounded-[24px] bg-sunken object-cover" />
								{#if img.caption}<span class="line-clamp-2 px-4 pb-2 pt-1 font-ui text-[13px] text-text-3">{img.caption}</span>{/if}
							</button>
						{/each}
					</div>
				{:else}
					<EmptyState title={t('detail.noScreenshots')} body={t('detail.noScreenshotsBody')}>
						{#snippet icon()}<Icon name="image" />{/snippet}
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
		<Dialog.Body class="!p-2">
			<img src={b.images[imageIndex]?.url} alt={b.images[imageIndex]?.caption ?? ''} class="max-h-[65vh] w-full rounded-[16px] object-contain" />
			{#if b.images[imageIndex]?.caption}<p class="m-0 px-3 pb-2 font-ui text-[14px] text-text-2">{b.images[imageIndex]?.caption}</p>{/if}
		</Dialog.Body>
		<Dialog.Footer>
			<Button variant="ghost" icon="chevron_left" disabled={imageIndex === 0} onclick={() => imageIndex--}>{t('common.previous')}</Button>
			<Button variant="secondary" icon="chevron_right" iconEnd disabled={imageIndex >= b.images.length - 1} onclick={() => imageIndex++}>{t('common.next')}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
