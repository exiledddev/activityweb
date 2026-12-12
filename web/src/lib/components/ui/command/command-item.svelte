<script lang="ts">
	import { Command as CommandPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: CommandPrimitive.ItemProps = $props();
</script>

<CommandPrimitive.Item
	bind:ref
	data-slot="command-item"
	class={cn(
		'flex h-12 cursor-default select-none items-center gap-3 rounded-[24px] px-4 text-[15px] font-semibold text-text outline-none data-[disabled]:opacity-45 data-[selected]:bg-hover [--f5-icon-size:20px] [&_.f5-icon]:text-text-2',
		className
	)}
	{...restProps}
/>
