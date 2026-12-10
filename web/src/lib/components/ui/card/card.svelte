<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	// Concept/ncf: the site's gray tile (.bx.gray): radius 30, no border, no shadow, padding 34.
	let {
		ref = $bindable(null),
		href,
		class: className,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLElement>> & { href?: string } = $props();
</script>

<svelte:element
	this={href ? 'a' : 'section'}
	bind:this={ref}
	{href}
	data-slot="card"
	class={cn(
		'flex min-w-0 flex-col gap-2.5 rounded-[30px] bg-panel p-[22px] text-text phone:p-[34px]',
		href && 'transition-colors duration-300 hover:bg-[var(--panel-hover)]',
		className
	)}
	{...restProps}
>
	{@render children?.()}
</svelte:element>
