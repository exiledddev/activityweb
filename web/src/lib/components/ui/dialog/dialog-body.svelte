<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	// The modal's darker inset (radius 24, concentric with the shell).
	let { ref = $bindable(null), class: className, children, ...restProps }: WithElementRef<HTMLAttributes<HTMLDivElement>> = $props();
</script>

<div bind:this={ref} data-slot="dialog-body" class={cn('f5-modal__body flex min-h-0 flex-col gap-3 overflow-auto', className)} {...restProps}>
	{@render children?.()}
</div>
