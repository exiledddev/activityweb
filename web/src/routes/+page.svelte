<script lang="ts">
	import { Button } from '#lib/components/ui/button/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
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
	import { note as noteText, noteBlocks, linkParts, type NoteKey } from '#lib/buildwatch-notes.js';
	import type { BuildSummary } from '#lib/api.js';
	import type { PageProps } from './$types';
	import { t, i18n } from '#lib/i18n/index.svelte.js';

	let { data }: PageProps = $props();
	const o = $derived(data.overview);

	// Hero info buttons about the old BuildWatch site; texts live in #lib/buildwatch-notes.ts.
	let note = $state<NoteKey>('happened');
	// Both notes are written by tlafinas; the header shows who is speaking.
	const NOTE_AUTHOR = 'tlafinas';
	let authorImgFailed = $state(false);
	let noteOpen = $state(false);
	const noteData = $derived(noteText(note));
	const noteBody = $derived(noteBlocks(noteData.body));
	function showNote(key: NoteKey) {
		note = key;
		noteOpen = true;
	}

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
	<div use:reveal class="site-container flex flex-col pb-20 pt-6 phone:pt-10">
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

		<!-- Hero: centred, the only mesh on the page (R-002) -->
		<section class="mesh-hero items-center gap-3 !px-5 !pb-14 !pt-10 text-center phone:gap-4 phone:!px-6 phone:!pb-40 phone:!pt-20" data-reveal>
			<p class="type-eyebrow hero-eyebrow">{t('home.eyebrow', { date: today, count: o.counts.builds })}</p>
			<h1 class="type-hero m-0 max-w-[18ch] !text-[32px] phone:!text-[56px]">{t('home.heroTitle')}</h1>
			<p class="hero-body max-w-[58ch] text-[14px] phone:text-[16px]">
				{t('home.heroBody')}
			</p>
			<div class="mt-1 flex flex-wrap justify-center gap-2 phone:mt-3 phone:gap-2.5">
				<a href="/builds" class="inline-flex h-10 items-center rounded-sm px-3.5 text-[13px] phone:h-[46px] phone:px-[22px] phone:text-[15px] font-semibold hero-primary transition-opacity duration-150 hover:opacity-90 active:translate-y-px">{t('home.seeEveryBuild')}</a>
				<a href="/method" class="inline-flex h-10 items-center rounded-sm px-3.5 text-[13px] phone:h-[46px] phone:px-[22px] phone:text-[15px] font-semibold hero-secondary transition-colors duration-150 hover:bg-white/20 active:translate-y-px">{t('home.howScoring')}</a>
				<button type="button" class="inline-flex h-10 items-center rounded-sm px-3.5 text-[13px] phone:h-[46px] phone:px-[22px] phone:text-[15px] font-semibold hero-secondary transition-colors duration-150 hover:bg-white/20 active:translate-y-px" onclick={() => showNote('happened')}>{t('notes.happened.title')}</button>
				<button type="button" class="inline-flex h-10 items-center rounded-sm px-3.5 text-[13px] phone:h-[46px] phone:px-[22px] phone:text-[15px] font-semibold hero-secondary transition-colors duration-150 hover:bg-white/20 active:translate-y-px" onclick={() => showNote('access')}>{t('notes.access.title')}</button>
			</div>
		</section>

		<!-- The race: the page's "product picture", lifted over the hero's lower edge -->
		<!-- Overall progress and time since release, lifted over the hero's lower edge -->
		<Card.Root class="relative z-10 mx-auto mt-6 w-full max-w-[1000px] gap-4 border-line-strong !p-4 phone:-mt-24 phone:gap-6 phone:!p-[22px]" data-reveal>
			<div class="flex flex-col items-center gap-1 text-center">
				<h2 class="type-section m-0">{t('home.overallTitle')}</h2>
				<p class="m-0 text-[12px] text-text-2 phone:text-[13px]">{t('home.overallIntro')}</p>
			</div>
			<OverallProgress builds={o.builds} />
			<SinceRelease />
		</Card.Root>

		<Card.Root class="relative mx-auto mt-4 w-full {expanded ? 'max-w-[1000px]' : 'max-w-[900px]'} border-line-strong !p-3 phone:mt-6 phone:!p-[22px]" data-reveal>
			<Tabs.Root bind:value={tab} class="gap-2.5">
			<div class="grid grid-cols-[minmax(0,1fr)_auto] items-center gap-x-3 gap-y-2.5 phone:flex phone:flex-wrap phone:justify-between">
				<div class="min-w-0">
					<h2 class="type-section m-0">{t('home.raceTitle')}</h2>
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

		<!-- Leading the race: one product block -->
		{#if top}
			<div class="mesh-section grain mt-24" data-reveal>
			<section class="flex flex-col items-center gap-3 text-center">
				<p class="type-eyebrow">{t('home.leading')}</p>
				<h2 class="type-title m-0">{top.name}</h2>
				<p class="m-0 max-w-[60ch] text-[15px] text-text-2"><Metrics text={top.summary} /></p>
				<p class="m-0 flex flex-wrap justify-center gap-x-1.5 text-[13px] text-text-3">
					{#each [top.author, vendorLabel(top.vendors), osLabel(top.os), t(top.verified ? 'common.verifiedByTester' : 'common.estimated')] as fact, i (i)}
						{#if i}<span aria-hidden="true">·</span>{/if}<span class="font-semibold text-text-2">{fact}</span>
					{/each}
				</p>
			</section>
			<div class="mx-auto mt-8 grid w-full max-w-[900px] grid-cols-1 gap-[18px] md:grid-cols-3">
				<Card.Root href="/builds/{top.id}" class="md:col-span-1">
					<p class="type-eyebrow">{t('common.activityScore')}</p>
					<p class="m-0 mt-1 flex items-baseline gap-0.5"><span class="type-number" use:countUp={top.score?.value ?? null}>{top.score?.value ?? '–'}</span>{#if top.score}<span class="type-heading text-[22px] text-text-2">%</span>{/if}</p>
					<Confidence score={top.score} />
					<ScoreBar value={top.score?.value ?? null} label={t('common.activityScore')} class="mt-auto" />
				</Card.Root>
				{#each [['nvidia', 'NVIDIA'], ['amd', 'AMD']] as [v, label] (v)}
					{@const best = o.bestVerified[v as 'nvidia' | 'amd']}
					<Card.Root href={best ? `/builds/${best.id}` : undefined}>
						<p class="type-eyebrow">{t('home.bestVerified', { vendor: label })}</p>
						<p class="m-0 mt-1 flex items-baseline gap-0.5"><span class="type-number" use:countUp={best?.score ?? null}>{best?.score ?? '–'}</span>{#if best}<span class="type-heading text-[22px] text-text-2">%</span>{/if}</p>
						<p class="m-0 text-[13px] text-text-2">{best ? best.name : t('home.noVerified')}</p>
						<ScoreBar value={best?.score ?? null} label={t('home.bestVerifiedScore', { vendor: label })} class="mt-auto" />
					</Card.Root>
				{/each}
			</div>
			<div class="flex justify-center pt-5">
				<Button href="/builds/{top.id}" variant="secondary">{t('home.open', { name: top.name })}</Button>
			</div>
			</div>
		{/if}

		<!-- Creator news from X -->
		<CreatorNews />

		<!-- Feature columns -->
		<div class="mt-24" data-reveal>
		<section class="flex flex-col items-center gap-3 text-center">
			<p class="type-eyebrow">{t('home.trustEyebrow')}</p>
			<h2 class="type-title m-0 max-w-[20ch]">{t('home.trustTitle')}</h2>
		</section>
		<div class="mt-8 grid grid-cols-1 gap-[18px] md:grid-cols-3">
			{#each [
				{ icon: ScaleIcon, title: t('home.workedOut'), body: t('home.workedOutBody'), fact: t('home.workedOutFact', { high: o.counts.highConfidence, total: o.counts.builds }) },
				{ icon: HistoryIcon, title: t('home.kept'), body: t('home.keptBody'), fact: t('home.keptFact', { count: o.counts.retired }) },
				{ icon: RadarIcon, title: t('home.tracked'), body: t('home.trackedBody'), fact: t('home.trackedFact', { count: tracked }) }
			] as f (f.title)}
				<Card.Root class="items-center text-center">
					<span class="mesh-empty-icon"><f.icon class="size-[22px]" strokeWidth={1.8} /></span>
					<h3 class="type-heading m-0 mt-1">{f.title}</h3>
					<p class="m-0 text-text-2">{f.body}</p>
					<p class="m-0 mt-auto pt-2 text-[12px] text-text-3">{f.fact}</p>
				</Card.Root>
			{/each}
		</div>
		</div>

		<!-- Recent activity -->
		<section class="flex flex-col items-center gap-3 pt-24 text-center" data-reveal>
			<p class="type-eyebrow">{t('home.recentEyebrow')}</p>
			<h2 class="type-title m-0">{t('home.recentTitle')}</h2>
			<p class="m-0 max-w-[56ch] text-[15px] text-text-2">{t('home.recentIntro', { events: o.counts.eventsLast7d, repos: o.counts.reposActiveLast7d })}</p>
		</section>
		<Card.Root class="mx-auto mt-8 w-full max-w-[760px]" data-reveal>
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

		<!-- Closing call to action -->
		<section class="mt-24 flex flex-col items-center gap-4 rounded-lg border border-line bg-panel px-6 py-14 text-center" data-reveal>
			<h2 class="type-title m-0 max-w-[22ch]">{t('home.ctaTitle')}</h2>
			<p class="m-0 max-w-[52ch] text-[15px] text-text-2">{t('home.ctaBody')}</p>
			<Button href="/method" size="lg">{t('home.ctaButton')}</Button>
		</section>
	</div>
{/if}

{#snippet rich(text: string)}
	{#each linkParts(text) as part, i (i)}
		{#if part.href}<a href={part.href} target="_blank" rel="noopener noreferrer" class="break-all font-semibold text-signal-hi underline-offset-2 hover:underline">{part.text}</a>{:else}{part.text}{/if}
	{/each}
{/snippet}

<Dialog.Root bind:open={noteOpen}>
	<Dialog.Content class="w-[calc(100vw-24px)] phone:w-[min(680px,calc(100vw-32px))]">
		<Dialog.Header class="gap-3 px-4 py-3.5 pr-12 phone:px-[18px] phone:py-4 phone:pr-14">
			<Dialog.Title class="!text-[17px] leading-snug phone:!text-[20px]">{noteData.title}</Dialog.Title>
			<a href="https://x.com/{NOTE_AUTHOR}" target="_blank" rel="noopener noreferrer" class="flex w-fit items-center gap-2.5">
				{#if authorImgFailed}
					<span class="grid size-9 place-items-center rounded-full bg-sunken text-[13px] font-semibold text-text-2" aria-hidden="true">{NOTE_AUTHOR.charAt(0).toUpperCase()}</span>
				{:else}
					<img src="https://unavatar.io/x/{NOTE_AUTHOR}?fallback=false" alt="" width="36" height="36" referrerpolicy="no-referrer" class="size-9 rounded-full bg-sunken object-cover" onerror={() => (authorImgFailed = true)} />
				{/if}
				<span class="flex flex-col leading-tight">
					<span class="text-[14px] font-semibold text-text">{NOTE_AUTHOR}</span>
					<span class="text-[12px] text-text-3">{t('home.noteAuthor', { handle: NOTE_AUTHOR })}</span>
				</span>
			</a>
		</Dialog.Header>
		<div class="flex min-h-0 flex-col gap-2.5 overflow-auto px-4 py-4 phone:gap-3 phone:p-5">
			{#each noteBody as block, i (i)}
				{#if block.kind === 'heading'}
					<h3 class="type-heading m-0 pt-2 text-text first:pt-0">{block.text}</h3>
				{:else if block.kind === 'list'}
					<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-[13.5px] leading-relaxed text-text-2 phone:text-[14px]">
						{#each block.items as item, j (j)}<li>{@render rich(item)}</li>{/each}
					</ul>
				{:else}
					<p class="m-0 text-[13.5px] leading-relaxed text-text-2 phone:text-[14px]">{@render rich(block.text)}</p>
				{/if}
			{/each}
		</div>
		<Dialog.Footer class="px-4 py-2.5 phone:px-[18px] phone:py-3.5">
			<Button variant="secondary" size="sm" onclick={() => (noteOpen = false)}>{t('common.close')}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
