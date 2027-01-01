<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import type { ReviewRepo } from '#lib/api.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { ago } from '#lib/format.js';
	import Cover from './Cover.svelte';

	// A repo in review: same card as a build row, but only who and since when. No score,
	// rank, stats or links until the review is done.
	let { repo }: { repo: ReviewRepo } = $props();
	// Most review repos live on GitHub; Cover falls back to the letter tile if the avatar 404s.
	const icons = $derived([`https://avatars.githubusercontent.com/${encodeURIComponent(repo.owner)}?s=96`]);
</script>

<div data-reveal class="race-item grid grid-cols-[auto_minmax(0,1fr)_auto] items-center gap-3 p-3 phone:gap-4">
	<Cover id={repo.name} name={repo.repo} {icons} class="!h-10 !w-10 phone:!h-12 phone:!w-12" />
	<span class="flex min-w-0 flex-col gap-0.5">
		<span class="truncate text-[16px] font-bold text-text">{repo.repo}</span>
		<span class="truncate font-ui text-[13px] text-text-3">
			{repo.owner} · {t('review.added', { ago: ago(repo.openedAt ?? repo.firstSeenAt) })}
		</span>
	</span>
	<!-- Phones show the hourglass only, so the owner line keeps its room. -->
	<span class="f5-badge shrink-0 !h-7 !px-2 text-text-2 phone:!px-3" title={t('review.badge')}>
		<Icon name="hourglass_top" class="[--f5-icon-size:14px]" /><span class="sr-only phone:not-sr-only">{t('review.badge')}</span>
	</span>
</div>
