<script lang="ts">
	import type { ReviewRepo } from '#lib/api.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { ago } from '#lib/format.js';
	import Cover from './Cover.svelte';
	import HourglassIcon from '@lucide/svelte/icons/hourglass';

	// A repo in review: same card as a build row, but only who and since when. No score,
	// rank, stats or links until the review is done.
	let { repo }: { repo: ReviewRepo } = $props();
	// Most review repos live on GitHub; Cover falls back to the letter tile if the avatar 404s.
	const icons = $derived([`https://avatars.githubusercontent.com/${encodeURIComponent(repo.owner)}?s=96`]);
</script>

<div data-reveal class="race-item grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 p-2.5 phone:gap-4 phone:px-4 phone:py-3">
	<Cover id={repo.name} name={repo.repo} {icons} class="!h-10 !w-10 !rounded-[9px] phone:!h-12 phone:!w-12 phone:!rounded-[10px]" />
	<span class="flex min-w-0 flex-col gap-0.5">
		<span class="truncate text-[14px] font-semibold text-text phone:text-[15px]">{repo.repo}</span>
		<span class="truncate text-[12px] text-text-3">
			{repo.owner} · {t('review.added', { ago: ago(repo.openedAt ?? repo.firstSeenAt) })}
		</span>
	</span>
	<!-- Phones show the hourglass only, so the owner line keeps its room. -->
	<span class="inline-grid size-7 shrink-0 place-items-center rounded-pill border border-line text-text-2 phone:inline-flex phone:h-6 phone:w-auto phone:gap-1 phone:px-[9px] phone:text-[12px] phone:font-semibold" title={t('review.badge')}>
		<HourglassIcon class="size-3.5" strokeWidth={1.8} aria-hidden="true" /><span class="sr-only phone:not-sr-only">{t('review.badge')}</span>
	</span>
</div>
