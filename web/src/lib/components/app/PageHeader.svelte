<script lang="ts">
	import type { Snippet } from 'svelte';

	// Centered page opening: eyebrow, giant title, one line, actions underneath.
	// w-full matters: site-page is a flex column and mx-auto would otherwise size the
	// header to its content, so one long nowrap child (a penalty tag) widened the page on phones.
	let { eyebrow, title, children, actions }: { eyebrow: string; title: string; children?: Snippet; actions?: Snippet } = $props();
</script>

<header class="mx-auto flex w-full min-w-0 max-w-[760px] flex-col items-center gap-3 pb-4 text-center" data-reveal>
	<p class="type-eyebrow">{eyebrow}</p>
	<h1 class="type-title m-0 break-words">{title}</h1>
	{#if children}<div class="flex max-w-[62ch] min-w-0 flex-col items-center gap-2 text-[15px] text-text-2 [overflow-wrap:anywhere]">{@render children()}</div>{/if}
	{#if actions}<div class="mt-2 flex flex-wrap items-center justify-center gap-2.5">{@render actions()}</div>{/if}
</header>
