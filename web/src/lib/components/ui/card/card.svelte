<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import type { Snippet } from 'svelte';
	import { cn, type WithElementRef } from '#lib/utils.js';

	// Card = Framework5 widget: an opaque shell (radius 32) with a darker inset body
	// (radius 24, concentric). A title goes in the shell's top gap (16 above, 14 below),
	// lined up with the body's content. `class` is split: outer-layout utilities
	// (margins, widths, grid placement) go on the shell, everything else on the body.
	let {
		ref = $bindable(null),
		href,
		title,
		subtitle,
		icon,
		actions,
		flush = false,
		tight = false,
		class: className,
		bodyClass,
		children,
		...restProps
	}: WithElementRef<HTMLAttributes<HTMLElement>> & {
		href?: string;
		title?: string;
		subtitle?: string;
		icon?: string;
		actions?: Snippet;
		flush?: boolean;
		tight?: boolean;
		bodyClass?: string;
	} = $props();

	const SHELL = /^(?:[a-z0-9-]+:)*!?(?:-?m[trblxy]?-|w-|max-w-|min-w-|h-|max-h-|min-h-|col-|row-|self-|order-|relative$|absolute$|sticky$|z-|hidden$|block$|flex-1$|basis-|justify-self-)/;
	const DROP = /^(?:[a-z0-9-]+:)*!?(?:p[trblxy]?-|border-line|border$)/;
	const split = $derived.by(() => {
		const shell: string[] = [];
		const body: string[] = [];
		for (const c of cn(className).split(/\s+/).filter(Boolean)) {
			if (DROP.test(c)) continue;
			(SHELL.test(c) ? shell : body).push(c);
		}
		return { shell: shell.join(' '), body: body.join(' ') };
	});
</script>

<svelte:element
	this={href ? 'a' : 'section'}
	bind:this={ref}
	{href}
	data-slot="card"
	class={cn('f5-widget text-text', flush && 'f5-widget--flush', split.shell)}
	{...restProps}
>
	{#if title || actions}
		<header class="f5-widget__head">
			<h2 class="f5-widget__title">
				{#if icon}<span class="f5-icon" aria-hidden="true">{icon}</span>{/if}{title}
				{#if subtitle}<span class="f5-widget__subtitle">{subtitle}</span>{/if}
			</h2>
			{#if actions}<div class="f5-widget__actions">{@render actions()}</div>{/if}
		</header>
	{/if}
	<div class={cn('f5-widget__body flex min-w-0 flex-col gap-3', tight && 'f5-widget__body--tight', split.body, bodyClass)}>
		{@render children?.()}
	</div>
</svelte:element>
