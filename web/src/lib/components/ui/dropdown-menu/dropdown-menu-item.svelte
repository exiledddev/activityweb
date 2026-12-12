<script lang="ts">
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: DropdownMenuPrimitive.ItemProps = $props();
</script>

<DropdownMenuPrimitive.Item
	bind:ref
	data-slot="dropdown-menu-item"
	class={cn(
		'flex h-11 cursor-default select-none items-center justify-between gap-4 rounded-[22px] px-4 text-[15px] font-semibold text-text outline-none data-[highlighted]:bg-hover data-[disabled]:opacity-45 [--f5-icon-size:18px]',
		className
	)}
	{...restProps}
/>
