<script lang="ts">
	import Metrics from './Metrics.svelte';
	import { t } from '#lib/i18n/index.svelte.js';
	import type { Score } from '#lib/api.js';
	import { progressColor, basisLabel } from '#lib/format.js';

	let { score }: { score: Score } = $props();
</script>

<div class="flex flex-col">
	{#each score.parts as p (p.key)}
		<div class="grid grid-cols-[minmax(0,1fr)_auto] gap-x-4 gap-y-1.5 border-b border-line py-3 last:border-0">
			<span class="flex flex-wrap items-baseline gap-x-2">
				<span class="text-[14px] font-semibold">{t(`score.parts.${p.key}.label`)}</span>
				<span class="font-ui text-[13px] text-text-3">{t('score.shareOfScore', { value: Math.round(p.weight * 100) })}</span>
			</span>
			<span class="text-right text-[14px] font-semibold tabular-nums">{p.value === null ? t('common.notMeasured') : t('common.percent', { value: Math.round(p.value) })}</span>
			<div class="col-span-2 mesh-bar" role="progressbar" aria-label={t(`score.parts.${p.key}.label`)} aria-valuemin={0} aria-valuemax={100} aria-valuenow={p.value ?? undefined}>
				<span style:width="{p.value ?? 0}%" style:background={progressColor(p.value)}></span>
			</div>
			<span class="col-span-2 font-ui text-[13px] text-text-3">{#if p.basis}{`${basisLabel(p.basis)} · `}{/if}<Metrics text={p.note} /></span>
		</div>
	{/each}
</div>
