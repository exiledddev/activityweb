<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	// Framework5 tabs: a pill track like the navbar; the selected tab is a solid accent pill.
	let { ref = $bindable(null), class: className, ...restProps }: TabsPrimitive.ListProps = $props();
</script>

<TabsPrimitive.List bind:ref data-slot="tabs-list" class={cn('f5-tabs [&::-webkit-scrollbar]:hidden', className)} {...restProps} />
