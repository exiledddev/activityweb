<script lang="ts">
	import { Tabs as TabsPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), class: className, ...restProps }: TabsPrimitive.TriggerProps = $props();
</script>

<TabsPrimitive.Trigger
	bind:ref
	data-slot="tabs-trigger"
	class={cn(
		'inline-flex h-9 shrink-0 items-center justify-center gap-1.5 whitespace-nowrap rounded-full px-4 text-[14px] font-semibold text-text-2 transition-colors duration-200 hover:text-text disabled:opacity-45 data-[state=active]:bg-nav-on data-[state=active]:text-nav-on-text data-[state=active]:[&_.text-text-3]:text-nav-on-text/60 [&_svg]:size-4',
		className
	)}
	{...restProps}
/>
