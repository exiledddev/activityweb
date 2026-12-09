<script lang="ts">
	import TriangleAlertIcon from '@lucide/svelte/icons/triangle-alert';
	import { cn } from '#lib/utils.js';

	// Graphics penalty note (text from renderPenalty() in #lib/format.js).
	// text-danger-hi is the readable red in both themes: light pink on dark, deep red on light.
	let { text, class: className }: { text: string; class?: string } = $props();
</script>

<span
	class={cn(
		'inline-flex w-fit max-w-full items-center gap-1.5 rounded-md bg-danger-soft px-2 py-0.5 text-[12px] font-medium text-danger-hi',
		className
	)}
	title={text}
>
	<TriangleAlertIcon class="size-[13px] shrink-0" strokeWidth={1.8} aria-hidden="true" />
	<span class="min-w-0 truncate">{text}</span>
</span>
