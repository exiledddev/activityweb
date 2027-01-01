<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import type { BuildSummary } from '#lib/api.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { ago, osLabel, vendorLabel, buildIcons, buildLinks, renderNote } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import ScoreBar from './ScoreBar.svelte';
	import PenaltyTag from './PenaltyTag.svelte';
	import ConsoleFps from './ConsoleFps.svelte';
	import IconTip from './IconTip.svelte';
	import { CHAOS_BUILD, startChaos } from '#lib/chaos.svelte.js';

	let { build, showRank = true, actions = false }: { build: BuildSummary; showRank?: boolean; actions?: boolean } = $props();
	const s = $derived(build.score?.value ?? null);
	const links = $derived(actions ? buildLinks(build) : []);
	const note = $derived(renderNote(build.renderRes));
	const icon = { download: 'download', source: 'code', community: 'group' };
	const activity = $derived(
		build.repo?.lastEventAt
			? t('build.lastActivity', { ago: ago(build.repo.lastEventAt) })
			: build.repo?.kind === 'untracked' || !build.repo
				? t('build.activityNotTrackable')
				: t('build.noActivity')
	);
	// Link buttons: small neutral carved pills (the accent stays with the page's one main action).
	const linkBtn = 'f5-btn f5-btn--sm relative z-10';
	const iconBtn = 'f5-btn f5-btn--ghost f5-btn--icon f5-btn--sm relative z-10';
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
		--rank-size: 20px;
		--rank-overhang: 3px;
		--rank-gap: 3px;
	}
	@media (width >= 641px) {
		.rank-avatar-lg {
			--rank-size: 22px;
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
		font: 700 11px/1 var(--f5-font);
		font-variant-numeric: tabular-nums;
		color: var(--f5-text);
		background: var(--f5-surface-3);
	}
	.rank-avatar-lg .rank-dot {
		font-size: 11px;
	}
</style>

{#if actions}
	<!-- Expanded: identity and score on top, the build's links in their own row underneath. -->
	<div data-reveal data-rank={showRank ? build.rank : null} class="race-item group relative flex flex-col gap-3 p-3 phone:p-4">
		<a href="/builds/{build.id}" class="absolute inset-0 rounded-[inherit]" aria-label={t('build.details', { name: build.name })}></a>
		<div class="grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 phone:grid-cols-[auto_minmax(0,1fr)_220px] phone:gap-4">
			{@render avatar('!h-11 !w-11 phone:!h-14 phone:!w-14', true)}
			<span class="flex min-w-0 flex-col gap-1">
				<span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1"><span class="min-w-0 truncate text-[16px] font-bold text-text phone:text-[17px]">{build.name}</span><ConsoleFps list={build.consoleFps} compact /></span>
				<span class="truncate font-ui text-[13px] text-text-3">
					{build.author} · {vendorLabel(build.vendors)} · {osLabel(build.os)} · {build.status ?? t('common.unknown')} · {t(build.verified ? 'common.verified' : build.oldTestScore != null ? 'common.notRetested' : 'common.estimated')}
				</span>
				<span class="hidden truncate font-ui text-[13px] text-text-3 phone:block">{activity}</span>
				{#if note}<PenaltyTag text={note.text} tone={note.tone} />{/if}
			</span>
			<span class="flex flex-col items-end gap-1.5 phone:items-stretch">
				<span class="flex items-baseline justify-end gap-1.5">
					<span class="type-heading text-[18px] tabular-nums phone:text-[22px]">{s ?? '–'}{#if s !== null}<span class="text-[15px] text-text-2">%</span>{/if}</span>
					{#if build.scoreDelta}
						<span class="font-ui text-[13px] text-text-3" title={t(build.scoreDelta > 0 ? 'score.deltaUp' : 'score.deltaDown', { value: Math.abs(build.scoreDelta) })}>{build.scoreDelta > 0 ? '+' : '−'}{Math.abs(build.scoreDelta)}</span>
					{/if}
				</span>
				<ScoreBar value={s} label={t('build.scoreFor', { name: build.name })} class="hidden phone:block" />
			</span>
		</div>
		<div class="flex flex-wrap items-center gap-2">
			{#each links as l (l.href + l.label)}
				{@const Icon_ = icon[l.kind]}
				<a href={l.href} target="_blank" rel="noopener noreferrer" class={linkBtn}>
					<span class="f5-btn__icon"><Icon name={Icon_} /></span><span class="f5-btn__label">{l.label}</span>
				</a>
			{/each}
			{#if build.id === CHAOS_BUILD && !links.length}
				<!-- Easter egg: Whiplash has no public source; this switches on chaos mode (#lib/chaos.svelte.ts). -->
				<button type="button" class={linkBtn} onclick={startChaos}><span class="f5-btn__icon"><Icon name="code" /></span><span class="f5-btn__label">{t('format.link.source')}</span></button>
			{/if}
			<span class="ml-auto hidden gap-1 phone:flex">
				<IconTip text={t('build.detailsButton')}>
					{#snippet children(tipProps)}
						<a {...tipProps} href="/builds/{build.id}" class={iconBtn} aria-label={t('build.details', { name: build.name })}><span class="f5-btn__icon"><Icon name="info" /></span></a>
					{/snippet}
				</IconTip>
				<IconTip text={t('build.compareButton')}>
					{#snippet children(tipProps)}
						<a {...tipProps} href="/compare?a={encodeURIComponent(build.id)}" class={iconBtn} aria-label={t('build.compareButton')}><span class="f5-btn__icon"><Icon name="balance" /></span></a>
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
		class="race-item grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 p-3 phone:grid-cols-[auto_minmax(0,1fr)_200px] phone:gap-4"
	>
		{@render avatar('', false)}
		<span class="flex min-w-0 flex-col gap-0.5">
			<span class="flex min-w-0 flex-wrap items-center gap-x-2 gap-y-1"><span class="min-w-0 truncate text-[16px] font-bold text-text">{build.name}</span><ConsoleFps list={build.consoleFps} compact /></span>
			<span class="truncate font-ui text-[13px] text-text-3">
				{build.author} · {vendorLabel(build.vendors)} · {osLabel(build.os)} · {build.status ?? t('common.unknown')} · {t(build.verified ? 'common.verified' : build.oldTestScore != null ? 'common.notRetested' : 'common.estimated')}
			</span>
			<span class="hidden truncate font-ui text-[13px] text-text-3 phone:block">{activity}</span>
			{#if note}<PenaltyTag text={note.text} tone={note.tone} />{/if}
		</span>
		<span class="flex flex-col items-end gap-1.5 phone:items-stretch">
			<span class="flex items-baseline justify-end gap-1.5">
				<span class="type-heading text-[20px] tabular-nums">{s ?? '–'}{#if s !== null}<span class="text-[14px] text-text-2">%</span>{/if}</span>
				{#if build.scoreDelta}
					<span class="font-ui text-[13px] text-text-3" title={t(build.scoreDelta > 0 ? 'score.deltaUp' : 'score.deltaDown', { value: Math.abs(build.scoreDelta) })}>{build.scoreDelta > 0 ? '+' : '−'}{Math.abs(build.scoreDelta)}</span>
				{/if}
			</span>
			<ScoreBar value={s} label={t('build.scoreFor', { name: build.name })} class="hidden phone:block" />
		</span>
	</a>
{/if}
