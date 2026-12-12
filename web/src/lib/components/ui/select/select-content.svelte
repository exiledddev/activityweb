<script lang="ts">
	import { Select as SelectPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, sideOffset = 8, collisionPadding = { top: 16, bottom: 124, left: 16, right: 16 }, children, ...restProps }: SelectPrimitive.ContentProps = $props();
</script>

<!-- Framework5 popup: rim + inset body + pill items (classes in framework5/site.css). -->
<SelectPrimitive.Portal>
	<SelectPrimitive.Content
		bind:ref
		{sideOffset}
		{collisionPadding}
		data-slot="select-content"
		class={cn(
			'popup-menu z-50 outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:duration-200 max-h-[min(400px,var(--bits-select-content-available-height))] min-w-[var(--bits-select-anchor-width)]',
			className
		)}
		{...restProps}
	>
		<SelectPrimitive.Viewport class="popup-menu__inset">
			{@render children?.()}
		</SelectPrimitive.Viewport>
	</SelectPrimitive.Content>
</SelectPrimitive.Portal>
