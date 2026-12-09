<script lang="ts">
	import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
	import { cn } from '#lib/utils.js';

	// Graphics penalty note (text from renderPenalty() in #lib/format.js).
	// text-danger-hi is the readable red in both themes: light pink on dark, deep red on light.
	// wrap: let long text run onto more lines (page headers) instead of truncating (cards).
	let { text, wrap = false, class: className }: { text: string; wrap?: boolean; class?: string } = $props();
</script>

<span
	class={cn(
		'inline-flex w-fit max-w-full gap-1.5 rounded-md bg-danger-soft px-2 py-0.5 text-[12px] font-medium text-danger-hi',
		wrap ? 'items-start text-left' : 'items-center',
		className
	)}
	title={wrap ? undefined : text}
>
	<TriangleAlertIcon class={cn('size-[13px] shrink-0', wrap && 'mt-[0.2em]')} strokeWidth={1.8} aria-hidden="true" />
	<span class={cn('min-w-0', wrap ? '[overflow-wrap:anywhere]' : 'truncate')}>{text}</span>
</span>
