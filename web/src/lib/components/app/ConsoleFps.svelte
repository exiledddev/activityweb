<script lang="ts">
	import type { ConsoleFps } from '#lib/api.js';
	import { t } from '#lib/i18n/index.svelte.js';

	// FPS per console profile under a build's name, on an RTX 5070 Ti: "=" the average of the build's fair runs,
	// "≈" (dotted border) an estimate for a build with no fair run. The note says where each number comes from.
	// Series S before Series X.
	// compact: smaller chips that sit on the same line as the build name (BuildRow).
	let { list, compact = false }: { list: ConsoleFps[] | null; compact?: boolean } = $props();
	const order = { 'series-s': 0, 'series-x': 1 } as const;
	const items = $derived(
		[...(list ?? [])].sort((a, b) => order[a.console] - order[b.console])
	);
</script>

{#if items.length}
	<span class="relative z-10 flex w-fit flex-wrap {compact ? 'gap-1' : 'gap-1.5 pt-1'}">
		{#each items as c, i (`${c.console}-${i}`)}
			<span
				class="inline-flex items-center gap-1 whitespace-nowrap rounded-full border bg-panel-2 font-ui text-text-2 {compact ? 'h-6 px-2.5 font-ui text-[13px]' : 'h-7 px-3 text-[13px]'} {c.estimated ? 'border-dashed border-line-strong' : 'border-transparent'}"
				title={c.note ?? t(c.estimated ? 'build.console.estimated' : 'build.console.averaged')}
			>
				{t(`build.console.${c.console}`)} ·
				<span class="font-semibold tabular-nums {c.console === 'series-s' ? 'text-chart-1' : 'text-chart-2'}">{c.estimated ? '≈' : c.averaged ? '=' : ''}{t('common.fps', { value: c.fps.toFixed(1) })}</span>
			</span>
		{/each}
	</span>
{/if}
