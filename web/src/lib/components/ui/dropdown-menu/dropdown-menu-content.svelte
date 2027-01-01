<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, sideOffset = 8, collisionPadding = { top: 16, bottom: 124, left: 16, right: 16 }, children, ...restProps }: DropdownMenuPrimitive.ContentProps = $props();
</script>

<!-- Framework5 popup: rim + inset body + pill items (classes in framework5/site.css). -->
<DropdownMenuPrimitive.Portal>
	<DropdownMenuPrimitive.Content
		bind:ref
		{sideOffset}
		{collisionPadding}
		data-slot="dropdown-menu-content"
		class={cn(
			'popup-menu z-50 outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:duration-200 min-w-[230px] max-h-[min(440px,var(--bits-dropdown-menu-content-available-height))]',
			className
		)}
		{...restProps}
	>
		<div class="popup-menu__inset">
			{@render children?.()}
		</div>
	</DropdownMenuPrimitive.Content>
</DropdownMenuPrimitive.Portal>
