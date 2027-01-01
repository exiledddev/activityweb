<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import type { ActivityEvent } from '#lib/api.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import { ago, date } from '#lib/format.js';

	let { event, showBuild = true }: { event: ActivityEvent; showBuild?: boolean } = $props();
	const icons = { commit: 'commit', release: 'package_2', tag: 'sell', fork: 'fork_right' };
	const iconName = $derived(icons[event.kind] ?? 'commit');
	const caption = $derived(
		[
			t(`event.kind.${event.kind}`),
			showBuild ? event.buildName : null,
			event.actor,
			event.timeIsEstimate ? t('event.firstSeen', { ago: ago(event.createdAt) }) : ago(event.createdAt)
		]
			.filter(Boolean)
			.join(' · ')
	);
</script>

<svelte:element
	this={event.url ? 'a' : 'div'}
	href={event.url ?? undefined}
	target={event.url ? '_blank' : undefined}
	rel={event.url ? 'noopener noreferrer' : undefined}
	data-reveal
	class="grid grid-cols-[auto_minmax(0,1fr)] items-center gap-3 rounded-[var(--f5-child-r,16px)] p-2 pr-4 transition-colors duration-150 hover:bg-[var(--f5-surface-2)]"
>
	<span class="mesh-empty-icon !size-10 [--f5-icon-size:20px] text-text-2"><Icon name={iconName} /></span>
	<span class="flex min-w-0 flex-col gap-0.5">
		<span class="truncate text-[15px] font-semibold text-text">{event.title || t(`event.kind.${event.kind}`)}</span>
		<span class="truncate font-ui text-[13px] text-text-3" title={date(event.createdAt, true)}>{caption}</span>
	</span>
</svelte:element>
