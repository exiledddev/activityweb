<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: TabsPrimitive.TriggerProps = $props();
</script>

<TabsPrimitive.Trigger bind:ref data-slot="tabs-trigger" class={cn('f5-tab disabled:opacity-45 [--f5-icon-size:20px]', className)} {...restProps} />
