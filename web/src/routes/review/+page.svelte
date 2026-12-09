<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import ReviewRow from '#lib/components/app/ReviewRow.svelte';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { ago } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import HourglassIcon from '@lucide/svelte/icons/hourglass';
	import type { PageProps } from './$types';

	let { data }: PageProps = $props();
	const repos = $derived(data.review?.repos ?? []);
</script>

<svelte:head><title>{t('review.title')} · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<PageHeader eyebrow={t('review.eyebrow', { count: repos.length })} title={t('review.heading')}>
		{t('review.intro')}
	</PageHeader>

	{#if data.error}
		<p class="m-0 text-center text-danger-hi" data-reveal>{data.error}</p>
	{:else if repos.length}
		<Card.Root class="mx-auto w-full max-w-[900px] gap-2 border-line-strong !p-3 phone:!p-[22px]" data-reveal>
			<ul class="m-0 flex list-none flex-col gap-2 p-0" aria-label={t('review.listLabel')}>
				{#each repos as r (r.name)}
					<li><ReviewRow repo={r} /></li>
				{/each}
			</ul>
			{#if data.review?.syncedAt}
				<p class="m-0 pt-1 text-center text-[12px] text-text-3">{t('review.updated', { ago: ago(data.review.syncedAt) })}</p>
			{/if}
		</Card.Root>
	{:else}
		<div class="mx-auto w-full max-w-[760px]" data-reveal>
			<EmptyState title={t('review.emptyTitle')} body={t('review.emptyBody')}>
				{#snippet icon()}<HourglassIcon strokeWidth={1.8} aria-hidden="true" />{/snippet}
			</EmptyState>
		</div>
	{/if}
</div>
