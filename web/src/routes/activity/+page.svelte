<script lang="ts">
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import EventRow from '#lib/components/app/EventRow.svelte';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { api, type ActivityEvent, type ActivityPage } from '#lib/api.js';
	import { ago } from '#lib/format.js';
	import { navigate } from '#lib/nav.js';
	import { page } from '$app/state';
	import ActivityIcon from '@lucide/svelte/icons/activity';
	import type { PageProps } from './$types';
	import { t } from '#lib/i18n/index.svelte.js';

	let { data }: PageProps = $props();

	let extra = $state<ActivityEvent[]>([]);
	let next = $state<{ before: string; beforeId: string } | null>(null);
	let loading = $state(false);
	$effect(() => {
		// reset paging when filters change
		extra = [];
		next = data.page?.nextBefore && data.page.nextBeforeId
			? { before: data.page.nextBefore, beforeId: data.page.nextBeforeId }
			: null;
	});
	const events = $derived([...(data.page?.events ?? []), ...extra]);

	const kind = $derived(page.url.searchParams.get('kind') ?? 'all');
	const build = $derived(page.url.searchParams.get('build') ?? 'all');
	const builds = $derived(data.overview?.builds ?? []);

	function setFilter(k: string, v: string) {
		const u = new URL(page.url.href);
		if (v === 'all') u.searchParams.delete(k);
		else u.searchParams.set(k, v);
		navigate(u.pathname + u.search, { reset: false });
	}

	async function more() {
		if (!next) return;
		loading = true;
		const p = new URLSearchParams(page.url.search);
		p.set('before', next.before);
		p.set('beforeId', next.beforeId);
		p.set('limit', '50');
		try {
			const res = await api<ActivityPage>(fetch, `/activity?${p}`);
			extra = [...extra, ...res.events];
			next = res.nextBefore && res.nextBeforeId
				? { before: res.nextBefore, beforeId: res.nextBeforeId }
				: null;
		} finally {
			loading = false;
		}
	}

	const repos = $derived(data.page?.repos ?? []);
	const nameFor = (id: string | null) => builds.find((b) => b.id === id)?.name ?? id ?? '';
</script>

<svelte:head><title>{t('activity.title')} · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<PageHeader eyebrow={t('activity.eyebrow', { count: data.overview?.counts.eventsLast7d ?? 0 })} title={t('activity.title')}>
		{t('activity.intro')}
	</PageHeader>

	<div class="flex flex-wrap items-center justify-center gap-2" data-reveal>
		<Tabs.Root value={kind} onValueChange={(v) => setFilter('kind', v)} class="min-w-0 max-w-full">
			<Tabs.List>
				<Tabs.Trigger value="all" class="h-7 px-[11px]">{t('common.all')}</Tabs.Trigger>
				<Tabs.Trigger value="commit" class="h-7 px-[11px]">{t('activity.commits')}</Tabs.Trigger>
				<Tabs.Trigger value="release" class="h-7 px-[11px]">{t('activity.releases')}</Tabs.Trigger>
				<Tabs.Trigger value="tag" class="h-7 px-[11px]">{t('activity.tags')}</Tabs.Trigger>
				<Tabs.Trigger value="fork" class="h-7 px-[11px]">{t('activity.forks')}</Tabs.Trigger>
			</Tabs.List>
		</Tabs.Root>
		<Select.Root type="single" value={build} onValueChange={(v) => setFilter('build', v)}>
			<Select.Trigger class="h-[34px] w-[220px]" aria-label={t('activity.filterByBuild')}>
				<span>{build === 'all' ? t('common.allBuilds') : nameFor(build)}</span>
			</Select.Trigger>
			<Select.Content>
				<Select.Item value="all" label={t('common.allBuilds')} />
				{#each builds.filter((b) => b.repo && b.repo.kind !== 'untracked') as b (b.id)}
					<Select.Item value={b.id} label={b.name} />
				{/each}
			</Select.Content>
		</Select.Root>
	</div>

	<Card.Root class="mx-auto w-full max-w-[820px]" data-reveal>
			{#if data.error}
				<p class="m-0 text-danger-hi">{data.error}</p>
			{:else if events.length}
				<div class="-mx-2.5 flex flex-col gap-1">
					{#each events as e (e.id)}<EventRow event={e} />{/each}
				</div>
				{#if next}
					<Button variant="secondary" class="self-start" onclick={more} disabled={loading} aria-busy={loading}>
						{#if loading}<span class="spin"></span>{t('common.loading')}{:else}{t('activity.loadOlder')}{/if}
					</Button>
				{/if}
			{:else}
				<EmptyState
					title={t('activity.empty')}
					body={t(data.page?.sync.lastRun ? 'activity.emptyFiltered' : 'activity.emptyFirst')}
				>
					{#snippet icon()}<ActivityIcon class="size-[22px]" strokeWidth={1.8} />{/snippet}
				</EmptyState>
			{/if}
		</Card.Root>

	<section class="mt-10 flex flex-col gap-[18px]" aria-labelledby="follow-heading">
		<div class="mx-auto flex w-full max-w-[640px] flex-col items-center [overflow-wrap:anywhere] gap-2 text-center" data-reveal>
			<h2 id="follow-heading" class="type-title m-0 text-[28px]">{t('activity.followTitle')}</h2>
			<p class="m-0 text-[15px] text-text-2">
				{t('activity.followIntro', { minutes: Math.round((data.page?.sync.intervalSeconds ?? 300) / 60) })}
				{#if data.page?.sync.lastRun}{t('activity.lastSync', { ago: ago(data.page.sync.lastRun.finishedAt) })}{/if}
			</p>
		</div>
		<div class="grid grid-cols-1 gap-3 sm:grid-cols-2 lg:grid-cols-3">
			{#each repos as r (r.key)}
				<a
					href="/builds/{r.buildId}"
					data-reveal
					class="flex min-w-0 flex-col gap-1 rounded-md border border-line bg-panel p-3.5 transition-colors duration-150 hover:border-line-strong"
				>
					<span class="flex justify-between gap-3 text-[14px]">
						<span class="truncate font-semibold">{r.retired ? t('activity.retiredSuffix', { name: r.buildName ?? nameFor(r.buildId) }) : (r.buildName ?? nameFor(r.buildId))}</span>
						<span class="shrink-0 text-[12px] text-text-3">{r.kind === 'github' ? t('activity.github') : r.kind === 'gitea' ? t('activity.gitea') : t('common.notTrackable')}</span>
					</span>
					<span class="line-clamp-2 text-[12px] text-text-3" title={r.lastError ?? r.untrackedReason ?? ''}>
						{#if r.kind === 'untracked'}{r.untrackedReason}{:else if r.lastError}{t('activity.readError')}{:else if r.lastOkAt}{t('activity.readAgo', { ago: ago(r.lastOkAt) })}{:else}{t('activity.notChecked')}{/if}
					</span>
				</a>
			{/each}
		</div>
	</section>
</div>
