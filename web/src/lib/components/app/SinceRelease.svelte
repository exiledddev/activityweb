<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { onMount } from 'svelte';
	import { t } from '#lib/i18n/index.svelte.js';

	// Time since the game's EXE was released. Hard-coded; not worked out from scores.
	const EXE_RELEASED = Date.parse('2026-11-23T14:36:00Z');

	let now = $state(Date.now());
	onMount(() => {
		const t = setInterval(() => (now = Date.now()), 1000);
		return () => clearInterval(t);
	});

	function parts(ms: number) {
		const s = Math.max(0, Math.floor(ms / 1000));
		return [
			{ v: Math.floor(s / 86400), u: 'since.days' },
			{ v: Math.floor((s % 86400) / 3600), u: 'since.hrs' },
			{ v: Math.floor((s % 3600) / 60), u: 'since.min' },
			{ v: s % 60, u: 'since.sec' }
		];
	}
	const since = $derived(parts(now - EXE_RELEASED));
</script>

<div class="flex flex-col items-center gap-2 border-t border-line pt-6 text-center">
	<p class="type-eyebrow m-0 inline-flex items-center gap-2"><Icon name="timer" class="[--f5-icon-size:18px]" /><span class="phone:hidden">{t('since.short')}</span><span class="hidden phone:inline">{t('since.long')}</span></p>
	<div class="flex gap-2 phone:gap-4">
		{#each since as p (p.u)}
			<span class="flex min-w-[56px] flex-col items-center gap-1 rounded-[20px] bg-panel py-2 phone:min-w-[72px]">
				<span class="text-[24px] font-bold leading-none tabular-nums phone:text-[32px]">{String(p.v).padStart(2, '0')}</span>
				<span class="font-ui text-[13px] text-text-3">{t(p.u)}</span>
			</span>
		{/each}
	</div>
	<p class="m-0 font-ui text-[13px] text-text-3">23 Nov 2026, 14:36 UTC</p>
</div>

