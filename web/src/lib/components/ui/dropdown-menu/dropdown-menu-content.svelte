<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, sideOffset = 6, ...restProps }: DropdownMenuPrimitive.ContentProps = $props();
</script>

<DropdownMenuPrimitive.Portal>
	<DropdownMenuPrimitive.Content
		bind:ref
		{sideOffset}
		data-slot="dropdown-menu-content"
		class={cn(
			'z-50 flex flex-col gap-0.5 rounded-[30px] bg-panel-2 p-2 text-text shadow-[inset_0_0_0_1px_var(--f5-line-strong),var(--f5-shadow-float)] outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:duration-200 min-w-[230px]',
			className
		)}
		{...restProps}
	/>
</DropdownMenuPrimitive.Portal>
