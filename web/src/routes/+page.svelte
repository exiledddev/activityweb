<script lang="ts">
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
	import PlugIcon from '@lucide/svelte/icons/plug-zap';
	import ActivityIcon from '@lucide/svelte/icons/activity';
	import ScaleIcon from '@lucide/svelte/icons/scale';
	import HistoryIcon from '@lucide/svelte/icons/history';
	import RadarIcon from '@lucide/svelte/icons/radar';
	import LayoutListIcon from '@lucide/svelte/icons/layout-list';
	import Rows3Icon from '@lucide/svelte/icons/rows-3';
	import LayoutGridIcon from '@lucide/svelte/icons/layout-grid';
	import GaugeIcon from '@lucide/svelte/icons/gauge';
	import VendorIcon from '#lib/components/app/brand/VendorIcon.svelte';
	import { prefs } from '#lib/prefs.svelte.js';
	import type { BuildSummary } from '#lib/api.js';
	import type { PageProps } from './$types';
	import { t, i18n } from '#lib/i18n/index.svelte.js';
	import OrbButton from '#lib/concept-ncf/OrbButton.svelte';
	import { edge, pband, notch, fitLines } from '#lib/concept-ncf/shape.js';

	let { data }: PageProps = $props();
	const o = $derived(data.overview);

	let tab = $state('all');
	const expanded = $derived(prefs.raceLayout === 'expanded');
	const lists = $derived.by(() => {
		const b: BuildSummary[] = o?.builds ?? [];
		return {
			all: b,
			nvidia: b.filter((x) => x.vendors.includes('nvidia')),
			amd: b.filter((x) => x.vendors.includes('amd')),
			lowend: b.filter((x) => x.lowEnd).sort((a, z) => (a.lowEnd!.rank ?? 99) - (z.lowEnd!.rank ?? 99))
		};
	});
	const top = $derived(o?.builds[0]);
	const today = $derived(new Date().toLocaleDateString(i18n.intl, { weekday: 'long', day: 'numeric', month: 'long' }));
	const tracked = $derived(o ? o.sync.trackedRepos : 0);

	// Concept/ncf: the hero title as stacked lines (the site's "Leading / media / systems").
	const heroLines = $derived.by(() => {
		const words = t('home.heroTitle').split(/\s+/).filter(Boolean);
		const n = Math.min(3, words.length);
		const target = words.join(' ').length / n;
		const lines: string[] = [];
		let cur = '';
		for (const w of words) {
			const next = cur ? `${cur} ${w}` : w;
			if (cur && next.length > target + 2 && lines.length < n - 1) {
				lines.push(cur);
				cur = w;
			} else cur = next;
		}
		lines.push(cur);
		return lines;
	});
	const podium = $derived((o?.builds ?? []).slice(0, 3));
</script>

<svelte:head><title>{t('home.title')}</title></svelte:head>

{#if !o}
	<div class="site-container site-page max-w-[680px]">
		<EmptyState title={t('home.unreachable')} body={data.overviewError ?? t('home.reloadToRetry')}>
			{#snippet icon()}<PlugIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
			{#snippet action()}<Button onclick={() => location.reload()}>{t('common.reload')}</Button>{/snippet}
		</EmptyState>
	</div>
{:else}
	<div use:reveal class="site-container flex flex-col pt-2">
		<!-- Discord: first block of the page -->
		<div class="mb-4"><DiscordBanner /></div>

		<!-- Creator credit, just above the hero -->
		<div class="mb-3 flex flex-wrap items-center justify-center gap-x-2 gap-y-1 text-[11.5px] text-text-3" data-reveal>
			<span>{t('home.createdBy')}</span>
			{#each ['tlafinas', 'nathanRdev'] as handle, i (handle)}
				{#if i}<span aria-hidden="true">&amp;</span>{/if}
				<CreatorChip {handle} small />
			{/each}
		</div>

		<!-- Concept/ncf hero: stacked uppercase title (second line coral), two pill-and-orb buttons, the gray art box. -->
		<section class="grid items-center gap-10 pb-6 pt-6 min-[900px]:grid-cols-[minmax(0,1.15fr)_minmax(0,0.85fr)] min-[900px]:pt-14" data-reveal>
			<div class="flex min-w-0 flex-col items-start">
				<p class="type-eyebrow">{t('home.eyebrow', { date: today, count: o.counts.builds })}</p>
				<h1 class="nc-fit m-0 mt-7 w-full" use:fitLines={108}>
					{#each heroLines as line, i (i)}<span class="nc-hl">{line}</span>{/each}
				</h1>
				<p class="m-0 mt-8 max-w-[480px] text-[17px] leading-relaxed text-text-2 phone:text-[19px]">{t('home.heroBody')}</p>
				<div class="mt-8 flex flex-wrap gap-3.5">
					<OrbButton href="/builds">{t('home.seeEveryBuild')}</OrbButton>
					<OrbButton href="/method" tone="light">{t('home.howScoring')}</OrbButton>
				</div>
			</div>
			<a href={top ? `/builds/${top.id}` : '/builds'} class="nc-armbox flex min-h-[420px] flex-col justify-between gap-6 p-7 phone:p-10">
				<span class="type-eyebrow">{t('home.leading')}</span>
				<span class="flex flex-col gap-1">
					<span class="font-display text-[clamp(40px,6vw,64px)] font-extrabold uppercase leading-[0.95] tracking-[-0.035em] text-text">{top?.name ?? '–'}</span>
					<span class="flex items-baseline gap-1 text-text"><span class="type-number text-[clamp(72px,11vw,132px)] leading-none" use:countUp={top?.score?.value ?? null}>{top?.score?.value ?? '–'}</span><span class="font-display text-[32px] font-extrabold">%</span></span>
				</span>
				<ol class="m-0 flex list-none flex-col gap-2 p-0">
					{#each podium as b, i (b.id)}
						<li class="flex items-center gap-3 rounded-full bg-panel-2 py-1.5 pl-1.5 pr-4">
							<span class="grid size-8 shrink-0 place-items-center rounded-full {i ? 'bg-panel text-text' : 'bg-[var(--coral)] text-white'} text-[13px] font-bold">{i + 1}</span>
							<span class="min-w-0 flex-1 truncate text-[15px] font-semibold text-text">{b.name}</span>
							<span class="text-[14px] font-semibold text-text-2">{b.score?.value ?? '–'}%</span>
						</li>
					{/each}
				</ol>
			</a>
		</section>
	</div>

	<!-- Concept/ncf dark zone: the slanted slab, then the race on near-black. -->
	<section class="nc-dz-wrap mt-10" aria-labelledby="race-title">
		<div class="nc-edge" use:edge aria-hidden="true"><svg></svg></div>
		<div class="nc-dz">
		<div class="site-container flex flex-col">
		<h2 id="race-title" class="type-title m-0 mb-10">{t('home.raceTitle')}</h2>

		<!-- The race: the page's "product picture", lifted over the hero's lower edge -->
		<!-- Overall progress and time since release, lifted over the hero's lower edge -->
		<Card.Root class="relative w-full gap-4 !p-5 phone:gap-6 phone:!p-[34px]" data-reveal>
			<div class="flex flex-col items-start gap-1">
				<h3 class="type-section m-0">{t('home.overallTitle')}</h3>
				<p class="m-0 text-[13px] text-text-2 phone:text-[15px]">{t('home.overallIntro')}</p>
			</div>
			<OverallProgress builds={o.builds} />
			<SinceRelease />
		</Card.Root>

		<Card.Root class="relative mt-[18px] w-full !p-3 phone:!p-[34px]" data-reveal>
			<Tabs.Root bind:value={tab} class="gap-2.5">
			<div class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2.5 phone:flex phone:flex-wrap phone:justify-between">
				<div class="min-w-0">
					<h3 class="type-section m-0">{t('home.raceTitle')}</h3>
					<p class="m-0 truncate text-[12px] text-text-2 phone:text-[13px]">{t('home.raceIntro', { ago: ago(o.builds[0]?.updatedAt) })}</p>
				</div>
				<div class="inline-flex rounded-md border border-line bg-sunken p-0.5 phone:order-2" role="group" aria-label={t('home.layout')}>
					<button type="button" aria-pressed={prefs.raceLayout === 'expanded'} title={t('home.expandedTip')} class="inline-flex h-7 w-8 items-center justify-center rounded-[6px] text-text-3 transition-colors hover:text-text aria-pressed:bg-panel aria-pressed:text-text aria-pressed:shadow-sm [&_svg]:size-4" onclick={() => (prefs.raceLayout = 'expanded')}><LayoutListIcon aria-hidden="true" /><span class="sr-only">{t('home.expanded')}</span></button>
					<button type="button" aria-pressed={prefs.raceLayout === 'compact'} title={t('home.compactTip')} class="inline-flex h-7 w-8 items-center justify-center rounded-[6px] text-text-3 transition-colors hover:text-text aria-pressed:bg-panel aria-pressed:text-text aria-pressed:shadow-sm [&_svg]:size-4" onclick={() => (prefs.raceLayout = 'compact')}><Rows3Icon aria-hidden="true" /><span class="sr-only">{t('home.compact')}</span></button>
				</div>
				<Tabs.List class="col-span-2 flex w-full phone:order-3 phone:ml-auto phone:w-fit">
					<Tabs.Trigger value="all" class="group h-auto min-h-7 flex-1 flex-col gap-0.5 px-2 py-1 phone:flex-none phone:flex-row phone:gap-1.5 phone:px-[11px] phone:py-0" aria-label={t('common.allBuilds')}><LayoutGridIcon class="!size-4 phone:!size-3.5" aria-hidden="true" /><span class="hidden text-[10px] leading-none group-data-[state=active]:inline phone:inline phone:text-[13px] phone:leading-normal">{t('common.all')}</span> <span class="hidden text-text-3 phone:inline">{lists.all.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="nvidia" class="group h-auto min-h-7 flex-1 flex-col gap-0.5 px-2 py-1 phone:flex-none phone:flex-row phone:gap-1.5 phone:px-[11px] phone:py-0 data-[state=active]:[&_svg]:text-[#76B900]" aria-label="NVIDIA"><VendorIcon vendor="nvidia" /><span class="hidden text-[10px] leading-none group-data-[state=active]:inline phone:inline phone:text-[13px] phone:leading-normal">NVIDIA</span> <span class="hidden text-text-3 phone:inline">{lists.nvidia.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="amd" class="group h-auto min-h-7 flex-1 flex-col gap-0.5 px-2 py-1 phone:flex-none phone:flex-row phone:gap-1.5 phone:px-[11px] phone:py-0 data-[state=active]:[&_svg]:text-[#ED1C24]" aria-label="AMD"><VendorIcon vendor="amd" /><span class="hidden text-[10px] leading-none group-data-[state=active]:inline phone:inline phone:text-[13px] phone:leading-normal phone:!hidden">AMD</span> <span class="hidden text-text-3 phone:inline">{lists.amd.length}</span></Tabs.Trigger>
					<Tabs.Trigger value="lowend" class="group h-auto min-h-7 flex-1 flex-col gap-0.5 px-2 py-1 phone:flex-none phone:flex-row phone:gap-1.5 phone:px-[11px] phone:py-0" aria-label={t('home.lowEnd')}><GaugeIcon class="!size-4 phone:!size-3.5" aria-hidden="true" /><span class="hidden text-[10px] leading-none group-data-[state=active]:inline phone:inline phone:text-[13px] phone:leading-normal">{t('home.lowEnd')}</span> <span class="hidden text-text-3 phone:inline">{lists.lowend.length}</span></Tabs.Trigger>
				</Tabs.List>
			</div>
				{#each Object.entries(lists) as [k, list] (k)}
					<Tabs.Content value={k} class="flex flex-col {expanded ? 'gap-2.5' : 'gap-2'}">
						{#if k === 'lowend'}
							<p class="m-0 px-2.5 text-[12px] text-text-3">
								{t('home.lowEndNote')}
							</p>
						{/if}
						{#each list.slice(0, 8) as b (b.id)}
							<BuildRow build={b} actions={expanded} />
						{/each}
					</Tabs.Content>
				{/each}
			</Tabs.Root>
			<a href="/builds" class="self-center pt-1 font-semibold text-signal-hi">{t('home.seeAll', { count: lists[tab as keyof typeof lists].length })}</a>
		</Card.Root>

		<!-- Under review: repos being checked, no score yet. Only shown when the list has entries. -->
		{#if data.review?.repos.length}
			<Card.Root class="relative mt-[18px] w-full gap-3 !p-3 phone:!p-[34px]" data-reveal>
				<div class="flex min-w-0 flex-col gap-0.5 px-1">
					<h3 class="type-section m-0">{t('review.homeTitle')}</h3>
					<p class="m-0 text-[12px] text-text-2 phone:text-[13px]">{t('review.homeIntro')}</p>
				</div>
				<ul class="m-0 grid list-none grid-cols-1 gap-2 p-0 md:grid-cols-2" aria-label={t('review.listLabel')}>
					{#each data.review.repos.slice(0, 6) as r (r.name)}
						<li class="min-w-0"><ReviewRow repo={r} /></li>
					{/each}
				</ul>
				<a href="/review" class="self-center pt-1 font-semibold text-signal-hi">{t('review.seeAll', { count: data.review.repos.length })}</a>
			</Card.Root>
		{/if}

		</div>
		</div>
		<div class="nc-edge nc-bottom" use:edge aria-hidden="true"><svg></svg></div>
	</section>

	<div use:reveal class="site-container flex flex-col pb-10">
		<!-- Leading the race: the site's NativeDraft card, a notch cut round its button. -->
		{#if top}
			<div class="relative mt-16" data-reveal>
			<div class="bg-panel px-6 pb-28 pt-8 phone:px-14 phone:pb-32 phone:pt-12" use:notch>
			<section class="flex flex-col items-start gap-4">
				<p class="type-eyebrow">{t('home.leading')}</p>
				<h2 class="m-0 font-display text-[clamp(44px,7vw,76px)] font-extrabold leading-[0.95] tracking-[-0.04em]">{top.name}</h2>
				<p class="m-0 max-w-[60ch] text-[17px] text-text-2 phone:text-[19px]"><Metrics text={top.summary} /></p>
				<p class="m-0 flex flex-wrap gap-x-1.5 text-[14px] text-text-3">
					{#each [top.author, vendorLabel(top.vendors), osLabel(top.os), t(top.verified ? 'common.verifiedByTester' : 'common.estimated')] as fact, i (i)}
						{#if i}<span aria-hidden="true">·</span>{/if}<span class="font-semibold text-text-2">{fact}</span>
					{/each}
				</p>
			</section>
			<div class="mt-10 grid w-full grid-cols-1 gap-[18px] md:grid-cols-3">
				<Card.Root href="/builds/{top.id}" class="!bg-panel-2 md:col-span-1">
					<p class="type-eyebrow">{t('common.activityScore')}</p>
					<p class="m-0 mt-1 flex items-baseline gap-0.5"><span class="type-number" use:countUp={top.score?.value ?? null}>{top.score?.value ?? '–'}</span>{#if top.score}<span class="type-heading text-[22px] text-text-2">%</span>{/if}</p>
					<Confidence score={top.score} />
					<ScoreBar value={top.score?.value ?? null} label={t('common.activityScore')} class="mt-auto" />
				</Card.Root>
				{#each [['nvidia', 'NVIDIA'], ['amd', 'AMD']] as [v, label] (v)}
					{@const best = o.bestVerified[v as 'nvidia' | 'amd']}
					<Card.Root href={best ? `/builds/${best.id}` : undefined} class="!bg-panel-2">
						<p class="type-eyebrow">{t('home.bestVerified', { vendor: label })}</p>
						<p class="m-0 mt-1 flex items-baseline gap-0.5"><span class="type-number" use:countUp={best?.score ?? null}>{best?.score ?? '–'}</span>{#if best}<span class="type-heading text-[22px] text-text-2">%</span>{/if}</p>
						<p class="m-0 text-[13px] text-text-2">{best ? best.name : t('home.noVerified')}</p>
						<ScoreBar value={best?.score ?? null} label={t('home.bestVerifiedScore', { vendor: label })} class="mt-auto" />
					</Card.Root>
				{/each}
			</div>
			</div>
			<div class="nc-nbtn absolute bottom-0 left-0"><OrbButton href="/builds/{top.id}">{t('home.open', { name: top.name })}</OrbButton></div>
			</div>
		{/if}

		<!-- Creator news from X -->
		<CreatorNews />

		<!-- Feature trio: the site's slanted band ("By the people, for the people"). -->
		<div class="mt-28" data-reveal>
		<h2 class="type-title m-0 max-w-[22ch]">{t('home.trustTitle')}</h2>
		<div class="nc-pband mt-12" use:pband>
			{#each [
				{ icon: ScaleIcon, title: t('home.workedOut'), body: t('home.workedOutBody'), fact: t('home.workedOutFact', { high: o.counts.highConfidence, total: o.counts.builds }) },
				{ icon: HistoryIcon, title: t('home.kept'), body: t('home.keptBody'), fact: t('home.keptFact', { count: o.counts.retired }) },
				{ icon: RadarIcon, title: t('home.tracked'), body: t('home.trackedBody'), fact: t('home.trackedFact', { count: tracked }) }
			] as f (f.title)}
				<div class="nc-pc">
					<span class="nc-pico"><f.icon strokeWidth={1.9} /></span>
					<h3 class="type-tile-title m-0 mt-6 text-[26px] phone:text-[28px]">{f.title}</h3>
					<p class="m-0 mt-2.5 max-w-[320px] text-[16px] text-text-2">{f.body}</p>
					<p class="m-0 mt-3 text-[13px] font-semibold text-text-3">{f.fact}</p>
				</div>
			{/each}
		</div>
		</div>

		<!-- Recent activity -->
		<section class="grid items-end gap-6 pt-28 min-[900px]:grid-cols-[1fr_1.4fr]" data-reveal>
			<div class="flex flex-col gap-4"><p class="type-eyebrow">{t('home.recentEyebrow')}</p>
			<h2 class="type-title m-0">{t('home.recentTitle')}</h2></div>
			<p class="m-0 max-w-[560px] text-[17px] text-text-2 phone:text-[19px]">{t('home.recentIntro', { events: o.counts.eventsLast7d, repos: o.counts.reposActiveLast7d })}</p>
		</section>
		<Card.Root class="mt-12 w-full" data-reveal>
			{#if o.recentActivity.length}
				<div class="-mx-2.5 flex flex-col gap-1">
					{#each o.recentActivity as e (e.id)}<EventRow event={e} />{/each}
				</div>
				<a href="/activity" class="self-center pt-1 font-semibold text-signal-hi">{t('home.seeAllActivity')}</a>
			{:else}
				<EmptyState
					title={t('home.noActivity')}
					body={t(o.sync.lastRun ? 'home.noActivityRan' : 'home.noActivityFirst')}
				>
					{#snippet icon()}<ActivityIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
				</EmptyState>
			{/if}
		</Card.Root>

		<!-- Closing band: near-black with grain, the big slab arrow. -->
		<section class="nc-band mt-24 flex flex-col items-start justify-between gap-8 p-8 phone:flex-row phone:items-center phone:px-16 phone:py-12" data-reveal>
			<div class="flex flex-col gap-4">
				<h2 class="m-0 max-w-[16ch] font-display text-[clamp(32px,4.6vw,56px)] font-bold leading-[1.02] tracking-[-0.03em] text-white">{t('home.ctaTitle')}</h2>
				<p class="m-0 max-w-[52ch] text-[16px] text-white/70">{t('home.ctaBody')}</p>
			</div>
			<a href="/method" class="nc-bigarrow flex w-[150px] shrink-0 flex-col gap-4 text-white phone:w-[190px]">
				<svg viewBox="0 0 120 120" class="size-[150px] phone:size-[190px]" aria-hidden="true"><g fill="currentColor"><rect x="10.5" y="9" width="100.5" height="15" /><path d="M10.5 98.9V109.5H21.1L110.6 20H89.4Z" /><path d="M96 45.9L111 30.9V109.5H96Z" /></g></svg>
				<span class="text-center text-[13px] font-semibold uppercase tracking-[0.3em] phone:text-[15px]">{t('home.ctaButton')}</span>
			</a>
		</section>
	</div>
{/if}

