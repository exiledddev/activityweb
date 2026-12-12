<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children: childrenProp, ...restProps }: DropdownMenuPrimitive.RadioItemProps = $props();
</script>

<DropdownMenuPrimitive.RadioItem
	bind:ref
	data-slot="dropdown-menu-radio-item"
	class={cn(
		'flex h-11 cursor-default select-none items-center justify-between gap-4 rounded-[22px] px-4 text-[15px] font-semibold text-text outline-none data-[highlighted]:bg-hover data-[disabled]:opacity-45 [--f5-icon-size:18px] data-[state=checked]:bg-signal data-[state=checked]:text-ink',
		className
	)}
	{...restProps}
>
	{#snippet children({ checked })}
		<span>{@render childrenProp?.({ checked })}</span>
		{#if checked}<Icon name="check" class="[--f5-icon-size:16px]" />{/if}
	{/snippet}
</DropdownMenuPrimitive.RadioItem>
