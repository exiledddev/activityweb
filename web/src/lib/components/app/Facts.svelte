<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	let { items }: { items: [string, string | number | null | undefined][] } = $props();
</script>

<dl class="m-0 flex flex-col">
	{#each items.filter(([, v]) => v !== undefined) as [k, v] (k)}
		<div class="grid grid-cols-[minmax(88px,1fr)_minmax(0,max-content)] gap-4 border-b border-line py-2.5 first:pt-0 last:border-0 last:pb-0">
			<dt class="font-ui text-[14px] text-text-3">{k}</dt>
			<dd class="m-0 text-right text-[15px] [overflow-wrap:anywhere] font-semibold text-text tabular-nums">{v ?? t('common.notMeasured')}</dd>
		</div>
	{/each}
</dl>
