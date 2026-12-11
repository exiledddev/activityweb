<script lang="ts">
	import type { ConsoleFps } from '#lib/api.js';
	import { t } from '#lib/i18n/index.svelte.js';

	// Average FPS per console profile under a build's name. Another tester's number (measured on their own PC)
	// gets a dashed border, an estimate (from a tester's run or the old test) a dotted one and "≈"; the note says where each number comes from. Ours first, then other testers', each
	// Series S before Series X; a console can appear once per tester.
	// compact: smaller chips that sit on the same line as the build name (BuildRow).
	let { list, compact = false }: { list: ConsoleFps[] | null; compact?: boolean } = $props();
	const order = { 'series-s': 0, 'series-x': 1 } as const;
	const items = $derived(
		[...(list ?? [])].sort((a, b) => Number(b.ours) - Number(a.ours) || order[a.console] - order[b.console])
	);
</script>

{#if items.length}
	<span class="relative z-10 flex w-fit flex-wrap {compact ? 'gap-1' : 'gap-1.5 pt-1'}">
		{#each items as c, i (`${c.console}-${c.ours}-${i}`)}
			<span
				class="inline-flex items-center gap-1 whitespace-nowrap rounded-sm border bg-panel text-text-3 {compact ? 'h-5 px-1.5 text-[11px]' : 'h-6 px-2 text-[12px]'} {c.ours ? 'border-line-strong' : c.estimated ? 'border-dotted border-line-strong' : 'border-dashed border-line-strong'}"
				title={c.note ?? t(c.ours ? 'build.console.ours' : c.estimated ? 'build.console.estimated' : 'build.console.theirs')}
			>
				{t(`build.console.${c.console}`)} ·
				<span class="font-semibold tabular-nums {c.console === 'series-s' ? 'text-chart-1' : 'text-chart-2'}">{c.estimated ? '≈' : ''}{t('common.fps', { value: c.fps.toFixed(1) })}</span>
			</span>
		{/each}
	</span>
{/if}
