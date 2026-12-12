<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	// Horizontal bars for one benchmark's FPS figures. One series, one mark colour; labels in text inks.
	let { rows, target, max }: { rows: { label: string; value: number | null; hint?: string }[]; target?: number | null; max?: number } = $props();
	const top = $derived(max ?? Math.max(target ?? 0, ...rows.map((r) => r.value ?? 0)) * 1.1);
</script>

<div class="flex flex-col gap-2.5" role="list">
	{#each rows as r (r.label)}
		<div class="grid grid-cols-[110px_minmax(0,1fr)_72px] items-center gap-3" role="listitem" title={r.hint}>
			<span class="text-[13px] text-text-2">{r.label}</span>
			<span class="relative h-3 rounded-pill bg-sunken">
				{#if r.value !== null}
					<span class="absolute inset-y-0 left-0 rounded-pill" style:width="{Math.min(100, (r.value / top) * 100)}%" style:background="var(--chart-1)"></span>
				{/if}
				{#if target}
					<span class="absolute -inset-y-1 w-px bg-text-3" style:left="{(target / top) * 100}%" aria-hidden="true"></span>
				{/if}
			</span>
			<span class="text-right text-[13px] font-semibold tabular-nums">{r.value === null ? t('common.notMeasured') : t('common.fps', { value: r.value })}</span>
		</div>
	{/each}
	{#if target}
		<p class="m-0 font-ui text-[13px] text-text-3">{t('fpsBars.targetLine', { target })}</p>
	{/if}
</div>
