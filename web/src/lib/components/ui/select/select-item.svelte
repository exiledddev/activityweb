<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { Select as SelectPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, value, label, children: childrenProp, ...restProps }: SelectPrimitive.ItemProps = $props();
</script>

<SelectPrimitive.Item
	bind:ref
	{value}
	data-slot="select-item"
	class={cn(
		'flex h-11 cursor-default select-none items-center justify-between gap-4 rounded-[22px] px-4 text-[15px] font-semibold text-text outline-none data-[highlighted]:bg-hover data-[disabled]:opacity-45 [--f5-icon-size:18px] data-[selected]:bg-signal data-[selected]:text-ink',
		className
	)}
	{...restProps}
>
	{#snippet children({ selected, highlighted })}
		<span class="truncate">
			{#if childrenProp}{@render childrenProp({ selected, highlighted })}{:else}{label || value}{/if}
		</span>
		{#if selected}<Icon name="check" class="[--f5-icon-size:16px]" />{/if}
	{/snippet}
</SelectPrimitive.Item>
