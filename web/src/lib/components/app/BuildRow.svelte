<script lang="ts">
	import type { BuildSummary } from '#lib/api.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { ago, osLabel, vendorLabel, buildIcons, buildLinks, renderPenalty } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import ScoreBar from './ScoreBar.svelte';
	import PenaltyTag from './PenaltyTag.svelte';
	import ConsoleFps from './ConsoleFps.svelte';
	import IconTip from './IconTip.svelte';
	import DownloadIcon from '@lucide/svelte/icons/download';
	import CodeIcon from '@lucide/svelte/icons/code';
	import UsersIcon from '@lucide/svelte/icons/users';
	import InfoIcon from '@lucide/svelte/icons/info';
	import ScaleIcon from '@lucide/svelte/icons/scale';
	import { CHAOS_BUILD, startChaos } from '#lib/chaos.svelte.js';

	let { build, showRank = true, actions = false }: { build: BuildSummary; showRank?: boolean; actions?: boolean } = $props();
	const s = $derived(build.score?.value ?? null);
	const links = $derived(actions ? buildLinks(build) : []);
	const penalty = $derived(renderPenalty(build.renderRes));
	const icon = { download: DownloadIcon, source: CodeIcon, community: UsersIcon };
	const activity = $derived(
		build.repo?.lastEventAt
			? t('build.lastActivity', { ago: ago(build.repo.lastEventAt) })
			: build.repo?.kind === 'untracked' || !build.repo
				? t('build.activityNotTrackable')
				: t('build.noActivity')
	);
	const base =
		'relative z-10 h-7 items-center gap-1.5 rounded-sm border px-2.5 text-[12px] font-semibold transition-colors duration-150 [&_svg]:size-3.5 phone:h-8 phone:px-3 phone:text-[13px] phone:[&_svg]:size-4';
	const quiet = `${base} border-line-strong bg-panel text-text hover:bg-hover`;
	// Details / Compare: icon only, no background; the tooltip names them.
	const iconBtn =
		'relative z-10 inline-grid size-8 place-items-center rounded-sm text-text-2 transition-colors duration-150 hover:text-text focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-ring [&_svg]:size-[18px]';
	const primary = `${base} border-transparent bg-signal text-ink hover:bg-signal-deep`;
</script>

<!-- Cover with the rank as a small badge on its bottom-right corner, cut out of the avatar ("eclipse"). -->
{#snippet avatar(coverClass: string, large: boolean)}
	{@const rank = showRank && build.rank ? build.rank : null}
	{@const ranked = rank != null}
	<span class="rank-avatar pointer-events-none relative inline-flex self-start {large ? 'rank-avatar-lg' : ''}" data-rank={rank}>
		<Cover id={build.id} name={build.name} icons={buildIcons(build)} class={coverClass} cutout={ranked} />
		{#if rank != null}
			<span class="rank-dot" aria-label={t('build.rank', { rank })}>{rank}</span>
		{:else if showRank}
			<span class="sr-only">{t('build.notRanked')}</span>
		{/if}
	</span>
{/snippet}

<style>
	/* Badge size and overhang; Cover's .cover-cutout mask reads the same vars. */
	.rank-avatar {
		--rank-size: 18px;
		--rank-overhang: 4px;
		--rank-gap: 2px;
	}
	@media (width >= 760px) {
		.rank-avatar-lg {
			--rank-size: 20px;
		}
	}
	.rank-dot {
		position: absolute;
		right: calc(var(--rank-overhang) * -1);
		bottom: calc(var(--rank-overhang) * -1);
		min-width: var(--rank-size);
		height: var(--rank-size);
		padding: 0 4px;
		border-radius: 999px;
		display: grid;
		place-items: center;
		font: 700 10px/1 var(--font);
		font-variant-numeric: tabular-nums;
		color: var(--text);
		background: var(--panel-2);
		border: 1px solid var(--line-strong);
	}
	.rank-avatar-lg .rank-dot {
		font-size: 11px;
	}
</style>

{#if actions}
	<!-- Expanded: identity and score on top, the build's links in their own row underneath. -->
	<div data-reveal data-rank={showRank ? build.rank : null} class="race-item group relative flex flex-col gap-2 p-2.5 phone:gap-2.5 phone:px-4 phone:py-3">
		<a href="/builds/{build.id}" class="absolute inset-0 rounded-[12px]" aria-label={t('build.details', { name: build.name })}></a>
		<div class="grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 phone:grid-cols-[auto_minmax(0,1fr)_220px] phone:gap-4">
			{@render avatar('!h-10 !w-10 !rounded-[9px] phone:!h-[60px] phone:!w-[60px] phone:!rounded-[12px]', true)}
			<span class="flex min-w-0 flex-col gap-1">
				<span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1"><span class="min-w-0 truncate text-[14px] font-semibold text-text phone:text-[15px]">{build.name}</span><ConsoleFps list={build.consoleFps} compact /></span>
				<span class="truncate text-[12px] text-text-3">
					{build.author} · {vendorLabel(build.vendors)} · {osLabel(build.os)} · {build.status ?? t('common.unknown')} · {t(build.verified ? 'common.verified' : 'common.estimated')}
				</span>
				<span class="hidden truncate text-[12px] text-text-3 phone:block">{activity}</span>
				{#if penalty}<PenaltyTag text={penalty} />{/if}
			</span>
			<span class="flex flex-col items-end gap-1.5 phone:items-stretch">
				<span class="flex items-baseline justify-end gap-1.5">
					<span class="type-heading text-[18px] tabular-nums phone:text-[22px]">{s ?? '–'}{#if s !== null}<span class="text-[15px] text-text-2">%</span>{/if}</span>
					{#if build.scoreDelta}
						<span class="text-[12px] text-text-3" title={t(build.scoreDelta > 0 ? 'score.deltaUp' : 'score.deltaDown', { value: Math.abs(build.scoreDelta) })}>{build.scoreDelta > 0 ? '+' : '−'}{Math.abs(build.scoreDelta)}</span>
					{/if}
				</span>
				<ScoreBar value={s} label={t('build.scoreFor', { name: build.name })} class="hidden phone:block" />
			</span>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			{#each links as l, i (l.href + l.label)}
				{@const Icon = icon[l.kind]}
				<a href={l.href} target="_blank" rel="noopener noreferrer" class="{i === 0 ? primary : quiet} inline-flex">
					<Icon aria-hidden="true" />{l.label}
				</a>
			{/each}
			{#if build.id === CHAOS_BUILD && !links.length}
				<!-- Easter egg: Whiplash has no public source; this switches on chaos mode (#lib/chaos.svelte.ts). -->
				<button type="button" class="{primary} inline-flex" onclick={startChaos}><CodeIcon aria-hidden="true" />{t('format.link.source')}</button>
			{/if}
			<span class="-mr-[7px] ml-auto hidden gap-1 phone:flex">
				<IconTip text={t('build.detailsButton')}>
					{#snippet children(tipProps)}
						<a {...tipProps} href="/builds/{build.id}" class={iconBtn} aria-label={t('build.details', { name: build.name })}><InfoIcon strokeWidth={1.8} aria-hidden="true" /></a>
					{/snippet}
				</IconTip>
				<IconTip text={t('build.compareButton')}>
					{#snippet children(tipProps)}
						<a {...tipProps} href="/compare?a={encodeURIComponent(build.id)}" class={iconBtn} aria-label={t('build.compareButton')}><ScaleIcon strokeWidth={1.8} aria-hidden="true" /></a>
					{/snippet}
				</IconTip>
			</span>
		</div>
	</div>
{:else}
	<a
		href="/builds/{build.id}"
		data-reveal
		data-rank={showRank ? build.rank : null}
		class="race-item grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 p-2.5 phone:grid-cols-[auto_minmax(0,1fr)_200px]"
	>
		{@render avatar('', false)}
		<span class="flex min-w-0 flex-col gap-0.5">
			<span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1"><span class="min-w-0 truncate text-[14px] font-semibold text-text">{build.name}</span><ConsoleFps list={build.consoleFps} compact /></span>
			<span class="truncate text-[12px] text-text-3">
				{build.author} · {vendorLabel(build.vendors)} · {osLabel(build.os)} · {build.status ?? t('common.unknown')} · {t(build.verified ? 'common.verified' : 'common.estimated')}
			</span>
			<span class="hidden truncate text-[12px] text-text-3 phone:block">{activity}</span>
			{#if penalty}<PenaltyTag text={penalty} />{/if}
		</span>
		<span class="flex flex-col items-end gap-1.5 phone:items-stretch">
			<span class="flex items-baseline justify-end gap-1.5">
				<span class="type-heading text-[20px] tabular-nums">{s ?? '–'}{#if s !== null}<span class="text-[14px] text-text-2">%</span>{/if}</span>
				{#if build.scoreDelta}
					<span class="text-[12px] text-text-3" title={t(build.scoreDelta > 0 ? 'score.deltaUp' : 'score.deltaDown', { value: Math.abs(build.scoreDelta) })}>{build.scoreDelta > 0 ? '+' : '−'}{Math.abs(build.scoreDelta)}</span>
				{/if}
			</span>
			<ScoreBar value={s} label={t('build.scoreFor', { name: build.name })} class="hidden phone:block" />
		</span>
	</a>
{/if}
