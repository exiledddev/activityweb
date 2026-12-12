<script lang="ts">
	import { Tooltip as TooltipPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, sideOffset = 8, children, ...restProps }: TooltipPrimitive.ContentProps = $props();
</script>

<TooltipPrimitive.Portal>
	<TooltipPrimitive.Content
		bind:ref
		data-slot="tooltip-content"
		{sideOffset}
		class={cn(
			'z-50 max-w-[280px] rounded-[12px] bg-tooltip px-3 py-2 text-[14px] font-semibold leading-snug text-tooltip-text shadow-[0_8px_24px_-8px_rgba(0,0,0,.6)] animate-in fade-in-0 duration-200 data-[state=closed]:animate-out data-[state=closed]:fade-out-0',
			className
		)}
		{...restProps}
	>
		{@render children?.()}
	</TooltipPrimitive.Content>
</TooltipPrimitive.Portal>
