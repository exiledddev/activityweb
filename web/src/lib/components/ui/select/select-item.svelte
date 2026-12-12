<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { Select as SelectPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, value, label, children: childrenProp, ...restProps }: SelectPrimitive.ItemProps = $props();
</script>

<SelectPrimitive.Item bind:ref {value} data-slot="select-item" class={cn('popup-menu__item', className)} {...restProps}>
	{#snippet children({ selected, highlighted })}
		<span class="truncate">
			{#if childrenProp}{@render childrenProp({ selected, highlighted })}{:else}{label || value}{/if}
		</span>
		{#if selected}<Icon name="check" />{/if}
	{/snippet}
</SelectPrimitive.Item>
