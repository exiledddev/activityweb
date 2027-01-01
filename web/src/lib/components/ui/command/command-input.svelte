<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { Command as CommandPrimitive } from 'bits-ui';
	import { cn } from '#lib/utils.js';

	let { ref = $bindable(null), value = $bindable(''), class: className, ...restProps }: CommandPrimitive.InputProps = $props();
</script>

<div class="flex h-14 items-center gap-3 rounded-[24px] bg-panel-2 px-5 shadow-[inset_0_0_0_1px_var(--f5-line)]" data-slot="command-input-wrapper">
	<Icon name="search" class="[--f5-icon-size:18px] shrink-0 text-text-3" />
	<CommandPrimitive.Input
		bind:ref
		bind:value
		data-slot="command-input"
		class={cn('w-full bg-transparent text-[16px] font-medium text-text outline-none placeholder:text-text-3 focus-visible:outline-none', className)}
		{...restProps}
	/>
</div>
