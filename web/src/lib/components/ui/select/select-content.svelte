<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, sideOffset = 6, children, ...restProps }: SelectPrimitive.ContentProps = $props();
</script>

<SelectPrimitive.Portal>
	<SelectPrimitive.Content
		bind:ref
		{sideOffset}
		data-slot="select-content"
		class={cn(
			'z-50 flex flex-col gap-0.5 rounded-[30px] bg-panel-2 p-2 text-text shadow-[inset_0_0_0_1px_var(--f5-line-strong),var(--f5-shadow-float)] outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:duration-200 max-h-[min(360px,var(--bits-select-content-available-height))] min-w-[var(--bits-select-anchor-width)] overflow-y-auto',
			className
		)}
		{...restProps}
	>
		<SelectPrimitive.Viewport class="flex flex-col gap-0.5">
			{@render children?.()}
		</SelectPrimitive.Viewport>
	</SelectPrimitive.Content>
</SelectPrimitive.Portal>
