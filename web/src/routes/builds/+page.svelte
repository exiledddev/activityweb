<script lang="ts">
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import * as Card from '#lib/components/ui/card/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import { Table } from '#lib/components/ui/table/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import Cover from '#lib/components/app/Cover.svelte';
	import Confidence from '#lib/components/app/Confidence.svelte';
	import ConsoleFps from '#lib/components/app/ConsoleFps.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { api, type BuildSummary } from '#lib/api.js';
	import { ago, osLabel, vendorLabel, num, buildIcons } from '#lib/format.js';
	import { navigate } from '#lib/nav.js';
	import Icon from '#lib/components/app/Icon.svelte';
	import { CHAOS_BUILD, startChaos } from '#lib/chaos.svelte.js';
	import type { PageProps } from './$types';
	import { t } from '#lib/i18n/index.svelte.js';

	let { data }: PageProps = $props();

	let vendor = $state('all');
	let q = $state('');
	let showRetired = $state(false);
	let retired = $state<BuildSummary[] | null>(null);
	type SortKey = 'score' | 'reported' | 'fps' | 'stability' | 'graphics' | 'activity' | 'name';
	let sort = $state<SortKey>('score');

	async function toggleRetired() {
		showRetired = !showRetired;
		if (showRetired && !retired) {
			const all = await api<{ builds: BuildSummary[] }>(fetch, '/builds?removed=true');
			retired = all.builds.filter((b) => b.removedAt);
		}
	}

	const val = (b: BuildSummary, k: SortKey): number | string => {
		switch (k) {
			case 'score': return b.score?.value ?? -1;
			case 'reported': return b.reportedScore ?? -1;
			case 'fps': return b.consoleFps?.find((c) => c.console === 'series-s')?.fps ?? -1;
			case 'stability': return b.metrics?.stability ?? -1;
			case 'graphics': return b.metrics?.graphics ?? -1;
			case 'activity': return b.repo?.lastEventAt ?? '';
			case 'name': return b.name.toLowerCase();
		}
	};

	const rows = $derived.by(() => {
		let list = [...(data.overview?.builds ?? []), ...(showRetired ? (retired ?? []) : [])];
		if (vendor === 'both') list = list.filter((b) => b.vendors.includes('nvidia') && b.vendors.includes('amd'));
		else if (vendor !== 'all') list = list.filter((b) => b.vendors.includes(vendor as 'nvidia' | 'amd'));
		const needle = q.trim().toLowerCase();
		if (needle) list = list.filter((b) => `${b.name} ${b.author}`.toLowerCase().includes(needle));
		return list.sort((a, b) => {
			const x = val(a, sort);
			const y = val(b, sort);
			if (sort === 'name') return x < y ? -1 : 1;
			return x < y ? 1 : x > y ? -1 : 0;
		});
	});

	// Column labels are i18n keys.
	const cols: [SortKey, string][] = [
		['score', 'common.score'],
		['reported', 'common.oldScore'],
		['fps', 'builds.colFps'],
		['stability', 'builds.colStability'],
		['graphics', 'builds.colGraphics'],
		['activity', 'builds.colLastChange']
	];
</script>

<svelte:head><title>{t('builds.title')} · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<PageHeader eyebrow={t('builds.eyebrow', { count: data.overview?.counts.builds ?? 0 })} title={t('builds.heading')}>
		{t('builds.intro')}
	</PageHeader>

	<div class="flex flex-wrap items-center justify-center gap-2" data-reveal>
		<Tabs.Root bind:value={vendor}>
			<Tabs.List>
				<Tabs.Trigger value="all" class="!h-10 !px-3 !text-[14px] phone:!px-4 phone:!text-[15px]">{t('common.all')}</Tabs.Trigger>
				<Tabs.Trigger value="nvidia" class="!h-10 !px-3 !text-[14px] phone:!px-4 phone:!text-[15px]">NVIDIA</Tabs.Trigger>
				<Tabs.Trigger value="amd" class="!h-10 !px-3 !text-[14px] phone:!px-4 phone:!text-[15px]">AMD</Tabs.Trigger>
				<Tabs.Trigger value="both" class="!h-10 !px-3 !text-[14px] phone:!px-4 phone:!text-[15px]">NVIDIA + AMD</Tabs.Trigger>
			</Tabs.List>
		</Tabs.Root>
		<Input bind:value={q} placeholder={t('builds.filter')} class="!min-h-[52px] w-[260px] !rounded-full !px-5" aria-label={t('builds.filterLabel')} />
		<Button variant="secondary" icon={showRetired ? 'visibility_off' : 'history'} onclick={toggleRetired}>
			{showRetired ? t('builds.hideRetired') : t('builds.showRetired', { count: data.overview?.counts.retired ?? 0 })}
		</Button>
	</div>

	<Card.Root tight data-reveal>
		<Table class="max-phone:table-fixed">
			<thead>
				<tr>
					<th class="w-8 phone:w-10">#</th>
					<th aria-sort={sort === 'name' ? 'ascending' : undefined}><button class="f5-table__sort" onclick={() => (sort = 'name')}>{t('builds.colBuild')}<span class="f5-table__sort-icon"><span class="f5-icon" aria-hidden="true">{sort === 'name' ? 'arrow_upward' : 'unfold_more'}</span></span></button></th>
					{#each cols as [k, label], i (k)}
						<th class="f5-table__num num whitespace-nowrap {i > 2 ? 'hidden xl:table-cell' : i > 1 ? 'hidden lg:table-cell' : i > 0 ? 'hidden phone:table-cell' : 'max-phone:w-[96px]'}" aria-sort={sort === k ? 'descending' : undefined}>
							<button class="f5-table__sort" onclick={() => (sort = k)}>
								{t(label)}<span class="f5-table__sort-icon"><span class="f5-icon" aria-hidden="true">{sort === k ? 'arrow_upward' : 'unfold_more'}</span></span>
							</button>
						</th>
					{/each}
				</tr>
			</thead>
			<tbody>
				{#each rows as b (b.id)}
					<tr class="cursor-pointer" onclick={() => navigate(`/builds/${b.id}`)}>
						<td class="text-text-3">{b.rank ?? '–'}</td>
						<td>
							<a href="/builds/{b.id}" class="flex min-w-0 items-center gap-3 phone:min-w-[220px]" onclick={(e) => e.stopPropagation()}>
								<Cover id={b.id} name={b.name} icons={buildIcons(b)} class="!hidden !h-8 !w-8 !text-[13px] phone:!flex" />
								<span class="flex min-w-0 flex-col">
									<span class="truncate text-[16px] font-bold">{b.name}</span>
									<span class="truncate font-ui text-[13px] text-text-3">
										<span class="phone:hidden">{vendorLabel(b.vendors)}</span><span class="hidden phone:inline">{vendorLabel(b.vendors)} · {osLabel(b.os)} · {b.removedAt ? t('common.retired') : `${b.status ?? t('common.unknown')} · ${t(b.verified ? 'common.verified' : b.oldTestScore != null ? 'common.notRetested' : 'common.estimated')}`}</span>
									</span>
									<ConsoleFps list={b.consoleFps} />
								</span>
							</a>
							{#if b.id === CHAOS_BUILD}
								<!-- Whiplash has no public source: this "Source" button starts chaos mode (#lib/chaos.svelte.ts). -->
								<button type="button" class="f5-btn f5-btn--sm mt-2" onclick={(e) => { e.stopPropagation(); startChaos(); }}><span class="f5-btn__icon"><Icon name="code" /></span><span class="f5-btn__label">{t('format.link.source')}</span></button>
							{/if}
						</td>
						<td class="num">
							<span class="flex flex-col items-end">
								<b class="tabular-nums">{b.score?.value ?? '–'}{#if b.score?.value != null}<span class="font-normal text-text-3">%</span>{/if}</b>
								<span class="hidden phone:block"><Confidence score={b.score} /></span>
							</span>
						</td>
						<td class="hidden phone:table-cell num text-text-2">{b.reportedScore ?? '–'}</td>
						<td class="hidden lg:table-cell num">{#if b.consoleFps?.find((c) => c.console === 'series-s')}{@const s = b.consoleFps.find((c) => c.console === 'series-s')}<span class="text-text-3" title={t(s?.estimated ? 'builds.estimatedFps' : 'builds.averagedFps')}>{s?.estimated ? '≈' : '='}</span>{/if}{num(b.consoleFps?.find((c) => c.console === 'series-s')?.fps, 1)}</td>
						<td class="hidden xl:table-cell num">{b.metrics?.stability ?? '–'}</td>
						<td class="hidden xl:table-cell num">{b.metrics?.graphics ?? '–'}</td>
						<td class="hidden xl:table-cell num whitespace-nowrap text-text-2">
							{b.repo?.lastEventAt ? ago(b.repo.lastEventAt) : b.repo?.kind === 'untracked' || !b.repo ? t('common.notTrackable') : t('builds.noneSeen')}
						</td>
					</tr>
				{/each}
			</tbody>
		</Table>
		{#if !rows.length}<p class="m-0 p-6 text-center font-ui text-[14px] text-text-3">{t('common.nothingMatches')}</p>{/if}
	</Card.Root>
	<p class="m-0 text-center font-ui text-[13px] text-text-3" data-reveal>
		{t('builds.otherRigNote')}
	</p>
</div>
