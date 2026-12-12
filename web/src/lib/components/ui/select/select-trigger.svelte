<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { Select as SelectPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, children, ...restProps }: SelectPrimitive.TriggerProps = $props();
</script>

<SelectPrimitive.Trigger
	bind:ref
	data-slot="select-trigger"
	class={cn(
		'f5-input flex !min-h-12 items-center justify-between gap-2 text-left !text-[16px] font-medium outline-none data-[placeholder]:text-text-3 disabled:opacity-45 [&>span]:truncate',
		className
	)}
	{...restProps}
>
	{@render children?.()}
	<Icon name="expand_more" class="[--f5-icon-size:16px] shrink-0 text-text-3" />
</SelectPrimitive.Trigger>
