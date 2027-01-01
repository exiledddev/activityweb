<script lang="ts">
	import type { HTMLTableAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children, ...restProps }: WithElementRef<HTMLTableAttributes> = $props();
</script>

<div data-slot="table-container" class="relative w-full overflow-x-auto">
	<table
		bind:this={ref}
		data-slot="table"
		class={cn(
			'f5-table w-full caption-bottom text-[15px] max-phone:[&_:is(th,td)]:px-2.5 max-phone:[&_:is(th,td):first-child]:pl-3 max-phone:[&_:is(th,td):last-child]:pr-3 [&_th]:whitespace-nowrap [&_tbody_tr]:transition-colors [&_tbody_tr:hover]:bg-[var(--f5-surface-2)] [&_.num]:text-right [&_.num]:tabular-nums',
			className
		)}
		{...restProps}
	>
		{@render children?.()}
	</table>
</div>
