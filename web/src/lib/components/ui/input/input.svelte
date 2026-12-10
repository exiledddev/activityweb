<script lang="ts">
	import type { HTMLInputAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	let { ref = $bindable(null), value = $bindable(), class: className, ...restProps }: WithElementRef<HTMLInputAttributes> = $props();
</script>

<input
	bind:this={ref}
	bind:value
	data-slot="input"
	class={cn(
		'h-[48px] w-full min-w-0 rounded-[16px] border border-control-line bg-field px-[18px] text-[15px] font-medium text-text outline-none transition-[border-color,box-shadow] duration-150 placeholder:text-text-3 focus-visible:border-signal focus-visible:outline-none focus-visible:ring-[3px] focus-visible:ring-signal-soft disabled:opacity-45 aria-invalid:border-danger aria-invalid:ring-danger-soft',
		className
	)}
	{...restProps}
/>
