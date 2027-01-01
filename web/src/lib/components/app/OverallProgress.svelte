<script lang="ts">
	import type { Progress } from '#lib/api.js';
	import ProgressChart from './ProgressChart.svelte';
	import { t, i18n } from '#lib/i18n/index.svelte.js';
	import Rich from '#lib/i18n/Rich.svelte';

	// Overall progress per vendor, day by day: the best VERIFIED score at the end of each of the last
	// 14 days (server/src/progress.rs). Both charts share one scale. A rescore breaks the line.
	let { progress }: { progress: Progress } = $props();

	const days = $derived(progress.days);
	const rescore = $derived(progress.rescores[0]?.date ?? null);
	const scale = $derived.by(() => {
		const all = days.flatMap((d) => [d.nvidia?.score, d.amd?.score]).filter((v): v is number => v != null);
		const min = all.length ? Math.min(...all) : 50;
		return { lo: Math.max(0, Math.floor((min - 5) / 10) * 10), hi: 100 };
	});
	// 1 Jan 2027: both consoles on an RTX 5070 Ti in place of the fair test's own PC.
	const consoles = $derived(progress.rescores[0]?.key === 'consoles');
	const rescoreDay = $derived(
		rescore ? new Date(rescore + 'T12:00:00Z').toLocaleDateString(i18n.intl, { day: 'numeric', month: 'long', timeZone: 'UTC' }) : ''
	);
</script>

<div class="flex flex-col gap-5">
	{#if rescore}
		<ul class="f5-legend f5-legend--end" aria-hidden="true">
			<li class="f5-legend__item f5-tone-accent"><i class="f5-legend__key f5-legend__key--line"></i>{t(consoles ? 'progress.consoles' : 'progress.fairTest')}</li>
			<li class="f5-legend__item f5-tone-2"><i class="f5-legend__key f5-legend__key--dash"></i>{t(consoles ? 'progress.beforeConsoles' : 'progress.oldTest')}</li>
		</ul>
	{/if}
	<div class="grid grid-cols-1 gap-x-10 gap-y-8 lg:grid-cols-2">
		<ProgressChart vendor="nvidia" {days} {rescore} lo={scale.lo} hi={scale.hi} />
		<ProgressChart vendor="amd" {days} {rescore} lo={scale.lo} hi={scale.hi} />
	</div>
	<p class="m-0 text-center font-ui text-[13px] text-text-3">
		<Rich k={rescore ? (consoles ? 'progress.noteConsoles' : 'progress.noteRescore') : 'progress.note'} params={{ date: rescoreDay }} boldClass="font-semibold text-text-2" />
	</p>
</div>
