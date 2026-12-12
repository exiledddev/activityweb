<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { cn } from '#lib/utils.js';

	// Graphics penalty note (text from renderPenalty() in #lib/format.js).
	// text-danger-hi is the readable red in both themes: light pink on dark, deep red on light.
	// wrap: let long text run onto more lines (page headers) instead of truncating (cards).
	let { text, wrap = false, class: className }: { text: string; wrap?: boolean; class?: string } = $props();
</script>

<span
	class={cn(
		'inline-flex w-fit max-w-full gap-1.5 rounded-[14px] bg-danger-soft py-1 pl-2 pr-3 font-ui text-[13px] text-danger-hi',
		wrap ? 'items-start text-left' : 'items-center',
		className
	)}
	title={wrap ? undefined : text}
>
	<Icon name="warning" class={cn('[--f5-icon-size:16px] shrink-0', wrap && 'mt-[0.2em]')} />
	<span class={cn('min-w-0', wrap ? '[overflow-wrap:anywhere]' : 'truncate')}>{text}</span>
</span>
