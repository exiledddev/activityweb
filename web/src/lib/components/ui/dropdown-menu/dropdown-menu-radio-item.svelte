<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { DropdownMenu as DropdownMenuPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children: childrenProp, ...restProps }: DropdownMenuPrimitive.RadioItemProps = $props();
</script>

<DropdownMenuPrimitive.RadioItem bind:ref data-slot="dropdown-menu-radio-item" class={cn('popup-menu__item', className)} {...restProps}>
	{#snippet children({ checked })}
		<span class="truncate">{@render childrenProp?.({ checked })}</span>
		{#if checked}<Icon name="check" />{/if}
	{/snippet}
</DropdownMenuPrimitive.RadioItem>
