<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import BuildRow from '#lib/components/app/BuildRow.svelte';
	import EventRow from '#lib/components/app/EventRow.svelte';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import ScoreBar from '#lib/components/app/ScoreBar.svelte';
	import Confidence from '#lib/components/app/Confidence.svelte';
	import Cover from '#lib/components/app/Cover.svelte';
	import Metrics from '#lib/components/app/Metrics.svelte';
	import CreatorChip from '#lib/components/app/CreatorChip.svelte';
	import CreatorNews from '#lib/components/app/CreatorNews.svelte';
	import OverallProgress from '#lib/components/app/OverallProgress.svelte';
	import SinceRelease from '#lib/components/app/SinceRelease.svelte';
	import DiscordBanner from '#lib/components/app/DiscordBanner.svelte';
	import ReviewRow from '#lib/components/app/ReviewRow.svelte';
	import { reveal, countUp } from '#lib/components/app/motion.js';
	import { ago, osLabel, vendorLabel } from '#lib/format.js';
	import VendorIcon from '#lib/components/app/brand/VendorIcon.svelte';
	import { prefs } from '#lib/prefs.svelte.js';
	import type { BuildSummary } from '#lib/api.js';
	import type { PageProps } from './$types';
	import { t, i18n } from '#lib/i18n/index.svelte.js';

	let { data }: PageProps = $props();
	const o = $derived(data.overview);

	let tab = $state('all');
	const expanded = $derived(prefs.raceLayout === 'expanded');

	// The race is ranked by score; visitors can re-rank it by one of the score's parts.
	type RaceSort = 'score' | 'performance' | 'graphics';
	let sortBy = $state<RaceSort>('score');
	const sortLabels: Record<RaceSort, string> = { score: 'common.score', performance: 'score.parts.performance.label', graphics: 'score.parts.graphics.label' };
	const part = (b: BuildSummary, k: 'performance' | 'graphics') => b.score?.parts.find((p) => p.key === k)?.value ?? -1;
	const seriesS = (b: BuildSummary) => b.consoleFps?.find((c) => c.console === 'series-s')?.fps ?? -1;
	const total = (b: BuildSummary) => b.score?.value ?? -1;
	// Builds with no fair run still carry the old imported graphics rating: they rank under every fair-tested build.
	const oldRating = (b: BuildSummary) => !!b.fair?.basis?.includes('old graphics rating');
	const fidelity = (b: BuildSummary) => part(b, 'graphics') - (oldRating(b) ? 1000 : 0);
	const sorted = $derived.by(() => {
		const b: BuildSummary[] = o?.builds ?? [];
		if (sortBy === 'score') return b;
		// Ties on the part go to the faster build, then to the overall rank.
		const keyed = b.map((x, i) => ({ x, i, k: sortBy === 'performance' ? [part(x, 'performance'), seriesS(x)] : [fidelity(x), total(x)] }));
		keyed.sort((a, z) => z.k[0] - a.k[0] || z.k[1] - a.k[1] || a.i - z.i);
		// A build with only old-test results has no score, so no rank in any order.
		return keyed.map(({ x }, i) => ({ ...x, rank: x.score?.value == null ? undefined : i + 1 }));
	});
	const lists = $derived.by(() => {
		const b: BuildSummary[] = sorted;
		return {
			all: b,
			nvidia: b.filter((x) => x.vendors.includes('nvidia')),
			amd: b.filter((x) => x.vendors.includes('amd')),
			both: b.filter((x) => x.vendors.includes('nvidia') && x.vendors.includes('amd')),
			lowend: (o?.builds ?? []).filter((x) => x.lowEnd).sort((a, z) => (a.lowEnd!.rank ?? 99) - (z.lowEnd!.rank ?? 99))
		};
	});
	const top = $derived(o?.builds[0]);
	const today = $derived(new Date().toLocaleDateString(i18n.intl, { weekday: 'long', day: 'numeric', month: 'long' }));
	const tracked = $derived(o ? o.sync.trackedRepos : 0);
</script>

<svelte:head><title>{t('home.title')}</title></svelte:head>

{#if !o}
	<div class="site-container site-page max-w-[680px]">
		<EmptyState tone="critical" title={t('home.unreachable')} body={data.overviewError ?? t('home.reloadToRetry')}>
			{#snippet icon()}<Icon name="power_off" />{/snippet}
			{#snippet action()}<Button icon="refresh" onclick={() => location.reload()}>{t('common.reload')}</Button>{/snippet}
		</EmptyState>
	</div>
{:else}
	<div use:reveal class="site-container flex flex-col gap-6 pb-16 pt-10 phone:pt-14">
		<!-- Hero: centred, Framework5 landing type, the page's one accent action -->
		<section class="mx-auto flex max-w-[980px] flex-col items-center gap-5 text-center" data-reveal>
			<div class="flex flex-wrap items-center justify-center gap-x-2 gap-y-1 font-ui text-[13px] text-text-3">
				<span>{t('home.createdBy')}</span>
				{#each ['tlafinas', 'nathanRdev'] as handle, i (handle)}
					{#if i}<span aria-hidden="true">&amp;</span>{/if}
					<CreatorChip {handle} small />
				{/each}
			</div>
			<p class="type-eyebrow">{t('home.eyebrow', { date: today, count: o.counts.builds })}</p>
			<h1 class="type-hero m-0 max-w-[14ch]">{t('home.heroTitle')}</h1>
			<p class="f5-lead m-0 max-w-[52ch]">{t('home.heroBody')}</p>
			<div class="f5-btn-group mt-2 justify-center">
				<Button href="/builds" size="lg" icon="arrow_forward">{t('home.seeEveryBuild')}</Button>
				<Button href="/method" size="lg" variant="secondary" icon="balance">{t('home.howScoring')}</Button>
			</div>
		</section>

		<!-- Discord invite -->
		<div class="mx-auto mt-6 w-full max-w-[1000px]"><DiscordBanner /></div>

		<!-- Overall progress and time since release -->
		<Card.Root class="mx-auto w-full max-w-[1000px] gap-6" title={t('home.overallTitle')} subtitle={t('home.overallIntro')} data-reveal>
			{#if o.progress}<OverallProgress progress={o.progress} />{/if}
			<SinceRelease />
		</Card.Root>

		<!-- The race -->
		<Card.Root class="mx-auto w-full max-w-[1000px]" tight title={t('home.raceTitle')} subtitle={sortBy === 'score' ? t('home.raceIntro', { ago: ago(o.scoresUpdatedAt) }) : t('home.raceIntroBy', { by: t(sortLabels[sortBy]), ago: ago(o.scoresUpdatedAt) })} data-reveal>
			{#snippet actions()}
				{#if tab !== 'lowend'}
					<div class="race-sort f5-segmented f5-segmented--sm" role="group" aria-label={t('home.sortBy')}>
						{#each ['score', 'performance', 'graphics'] as const as k (k)}
							<button type="button" class="f5-segmented__item !px-3" aria-pressed={sortBy === k} onclick={() => (sortBy = k)}>{t(sortLabels[k])}</button>
						{/each}
					</div>
				{/if}
				<div class="f5-segmented f5-segmented--sm" role="group" aria-label={t('home.layout')}>
					<button type="button" class="f5-segmented__item !px-3" aria-pressed={prefs.raceLayout === 'expanded'} data-f5-tooltip={t('home.expandedTip')} title={t('home.expandedTip')} onclick={() => (prefs.raceLayout = 'expanded')}><Icon name="view_agenda" /><span class="sr-only">{t('home.expanded')}</span></button>
					<button type="button" class="f5-segmented__item !px-3" aria-pressed={prefs.raceLayout === 'compact'} title={t('home.compactTip')} onclick={() => (prefs.raceLayout = 'compact')}><Icon name="table_rows" /><span class="sr-only">{t('home.compact')}</span></button>
				</div>
			{/snippet}
			<Tabs.Root bind:value={tab} class="gap-2">
				<Tabs.List class="f5-tabs--block mb-1 phone:!w-fit">
					<Tabs.Trigger value="all" class="group !h-11 !px-2 sm:!px-2.5 phone:!px-4 !text-[15px] [--f5-icon-size:24px] phone:flex-none lg:!h-10 lg:[--f5-icon-size:20px]" aria-label={t('common.allBuilds')}><Icon name="grid_view" class="!text-[24px] sm:!text-[26px] lg:!text-[22px]" /><span class="hidden phone:group-data-[state=active]:inline lg:inline">{t('common.all')}</span> <span class="f5-badge hidden lg:inline-flex">{lists.all.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="nvidia" class="group !h-11 !px-2 sm:!px-2.5 phone:!px-4 !text-[15px] [--f5-icon-size:24px] phone:flex-none lg:!h-10 lg:[--f5-icon-size:20px]" aria-label="NVIDIA"><VendorIcon vendor="nvidia" class="!size-6 sm:!size-7 lg:!size-4" /><span class="hidden phone:group-data-[state=active]:inline lg:inline">NVIDIA</span> <span class="f5-badge hidden lg:inline-flex">{lists.nvidia.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="amd" class="group !h-11 !px-2 sm:!px-2.5 phone:!px-4 !text-[15px] [--f5-icon-size:24px] phone:flex-none lg:!h-10 lg:[--f5-icon-size:20px]" aria-label="AMD"><VendorIcon vendor="amd" class="!h-3 !w-[49px] lg:!h-[11px] lg:!w-[45px]" /> <span class="f5-badge hidden lg:inline-flex">{lists.amd.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="both" class="group !h-11 !px-2 sm:!px-2.5 phone:!px-4 !text-[15px] [--f5-icon-size:24px] phone:flex-none lg:!h-10 lg:[--f5-icon-size:20px]" aria-label="NVIDIA + AMD"><span class="inline-flex items-center gap-1"><VendorIcon vendor="nvidia" class="!size-5 lg:!size-4" /><VendorIcon vendor="amd" class="!h-2.5 !w-[41px] lg:!h-[11px] lg:!w-[45px]" /></span><span class="hidden phone:group-data-[state=active]:inline lg:inline">NVIDIA + AMD</span> <span class="f5-badge hidden lg:inline-flex">{lists.both.length}</span></Tabs.Trigger>
					{#if lists.lowend.length}
						<Tabs.Trigger value="lowend" class="group !h-11 !px-2 sm:!px-2.5 phone:!px-4 !text-[15px] [--f5-icon-size:24px] phone:flex-none lg:!h-10 lg:[--f5-icon-size:20px]" aria-label={t('home.lowEnd')}><Icon name="speed" class="!text-[24px] sm:!text-[26px] lg:!text-[22px]" /><span class="hidden phone:group-data-[state=active]:inline lg:inline">{t('home.lowEnd')}</span> <span class="f5-badge hidden lg:inline-flex">{lists.lowend.length}</span></Tabs.Trigger>
					{/if}
				</Tabs.List>
				{#each Object.entries(lists) as [k, list] (k)}
					<Tabs.Content value={k} class="flex flex-col gap-2">
						{#if k === 'lowend'}
							<p class="m-0 px-3 font-ui text-[13px] text-text-3">
								{t('home.lowEndNote')}
							</p>
						{/if}
						{#each list.slice(0, 8) as b (b.id)}
							<BuildRow build={b} actions={expanded} />
						{/each}
					</Tabs.Content>
				{/each}
			</Tabs.Root>
			<div class="flex justify-center py-2">
				<Button href="/builds" variant="ghost" icon="arrow_forward" iconEnd>{t('home.seeAll', { count: lists[tab as keyof typeof lists].length })}</Button>
			</div>
		</Card.Root>

		<!-- Under review: repos being checked, no score yet. Only shown when the list has entries. -->
		{#if data.review?.repos.length}
			<Card.Root class="mx-auto w-full max-w-[1000px]" tight title={t('review.homeTitle')} subtitle={t('review.homeIntro')} data-reveal>
				<ul class="m-0 grid list-none grid-cols-1 gap-2 p-0 md:grid-cols-2" aria-label={t('review.listLabel')}>
					{#each data.review.repos.slice(0, 6) as r (r.name)}
						<li class="min-w-0"><ReviewRow repo={r} /></li>
					{/each}
				</ul>
				<div class="flex justify-center py-2">
					<Button href="/review" variant="ghost" icon="arrow_forward" iconEnd>{t('review.seeAll', { count: data.review.repos.length })}</Button>
				</div>
			</Card.Root>
		{/if}

		<!-- Leading the race: one section widget, three nested stat widgets -->
		{#if top}
			<section class="mesh-section mt-16 flex flex-col items-center gap-8" data-reveal>
				<div class="flex flex-col items-center gap-4 text-center">
					<p class="type-eyebrow">{t('home.leading')}</p>
					<h2 class="type-title m-0">{top.name}</h2>
					<p class="f5-lead m-0 max-w-[60ch] !text-[18px]"><Metrics text={top.summary} /></p>
					<div class="flex flex-wrap justify-center gap-2">
						{#each [top.author, vendorLabel(top.vendors), osLabel(top.os), t(top.verified ? 'common.verifiedByTester' : 'common.estimated')] as fact, i (i)}
							<span class="f5-chip">{fact}</span>
						{/each}
					</div>
				</div>
				<div class="grid w-full max-w-[960px] grid-cols-1 gap-4 md:grid-cols-3">
					<Card.Root href="/builds/{top.id}">
						<span class="f5-stat">
							<span class="f5-stat__label">{t('common.activityScore')}</span>
							<span class="f5-stat__value"><span use:countUp={top.score?.value ?? null}>{top.score?.value ?? '–'}</span>{#if top.score}<span class="text-[0.5em] text-text-2">%</span>{/if}</span>
						</span>
						<Confidence score={top.score} />
						<ScoreBar value={top.score?.value ?? null} label={t('common.activityScore')} class="mt-auto" />
					</Card.Root>
					{#each [['nvidia', 'NVIDIA'], ['amd', 'AMD']] as [v, label] (v)}
						{@const best = o.bestVerified[v as 'nvidia' | 'amd']}
						<Card.Root href={best ? `/builds/${best.id}` : undefined}>
							<span class="f5-stat">
								<span class="f5-stat__label">{t('home.bestVerified', { vendor: label })}</span>
								<span class="f5-stat__value"><span use:countUp={best?.score ?? null}>{best?.score ?? '–'}</span>{#if best}<span class="text-[0.5em] text-text-2">%</span>{/if}</span>
							</span>
							<p class="m-0 font-ui text-[14px] text-text-2">{best ? best.name : t('home.noVerified')}</p>
							<ScoreBar value={best?.score ?? null} label={t('home.bestVerifiedScore', { vendor: label })} class="mt-auto" />
						</Card.Root>
					{/each}
				</div>
				<Button href="/builds/{top.id}" variant="secondary" icon="arrow_forward" iconEnd>{t('home.open', { name: top.name })}</Button>
			</section>
		{/if}

		<!-- Creator news from X -->
		<CreatorNews />

		<!-- Feature columns -->
		<section class="mt-16 flex flex-col gap-8" data-reveal>
			<div class="flex flex-col items-center gap-4 text-center">
				<p class="type-eyebrow">{t('home.trustEyebrow')}</p>
				<h2 class="type-title m-0 max-w-[20ch]">{t('home.trustTitle')}</h2>
			</div>
			<div class="grid grid-cols-1 gap-6 md:grid-cols-3">
				{#each [
					{ icon: 'balance', title: t('home.workedOut'), body: t('home.workedOutBody'), fact: t('home.workedOutFact', { high: o.counts.highConfidence, total: o.counts.builds }) },
					{ icon: 'history', title: t('home.kept'), body: t('home.keptBody'), fact: t('home.keptFact', { count: o.counts.retired }) },
					{ icon: 'radar', title: t('home.tracked'), body: t('home.trackedBody'), fact: t('home.trackedFact', { count: tracked }) }
				] as f (f.title)}
					<Card.Root title={f.title} icon={f.icon}>
						<p class="m-0 text-text-2">{f.body}</p>
						<p class="m-0 mt-auto pt-2 font-ui text-[13px] text-text-3">{f.fact}</p>
					</Card.Root>
				{/each}
			</div>
		</section>

		<!-- Recent activity -->
		<section class="mt-16 flex flex-col items-center gap-4 text-center" data-reveal>
			<p class="type-eyebrow">{t('home.recentEyebrow')}</p>
			<h2 class="type-title m-0">{t('home.recentTitle')}</h2>
			<p class="f5-lead m-0 max-w-[56ch] !text-[18px]">{t('home.recentIntro', { events: o.counts.eventsLast7d, repos: o.counts.reposActiveLast7d })}</p>
		</section>
		<Card.Root class="mx-auto mt-2 w-full max-w-[800px]" tight data-reveal>
			{#if o.recentActivity.length}
				<div class="flex flex-col gap-1">
					{#each o.recentActivity as e (e.id)}<EventRow event={e} />{/each}
				</div>
				<div class="flex justify-center py-2">
					<Button href="/activity" variant="ghost" icon="arrow_forward" iconEnd>{t('home.seeAllActivity')}</Button>
				</div>
			{:else}
				<EmptyState title={t('home.noActivity')} body={t(o.sync.lastRun ? 'home.noActivityRan' : 'home.noActivityFirst')}>
					{#snippet icon()}<Icon name="timeline" />{/snippet}
				</EmptyState>
			{/if}
		</Card.Root>

		<!-- Closing call to action -->
		<section class="mesh-section mt-16 flex flex-col items-center gap-5 text-center" data-reveal>
			<h2 class="type-title m-0 max-w-[22ch]">{t('home.ctaTitle')}</h2>
			<p class="f5-lead m-0 max-w-[52ch] !text-[18px]">{t('home.ctaBody')}</p>
			<Button href="/method" size="lg" variant="secondary" icon="balance">{t('home.ctaButton')}</Button>
		</section>
	</div>
{/if}

<style>
	/* Phones: the sort and layout switches don't fit side by side, so they wrap instead of sticking out of the card. */
	@media (max-width: 640px) {
		:global(.f5-widget__actions:has(> .race-sort)) {
			flex-wrap: wrap;
			justify-content: flex-end;
			max-width: 100%;
		}
	}
</style>

