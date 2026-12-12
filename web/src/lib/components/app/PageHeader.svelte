<script lang="ts">
	import type { Snippet } from 'svelte';

	// Centered page opening (Framework5 type): eyebrow, h1, lead, actions underneath.
	// w-full matters: site-page is a flex column and mx-auto would otherwise size the
	// header to its content, so one long nowrap child (a penalty tag) widened the page on phones.
	let { eyebrow, title, children, actions }: { eyebrow: string; title: string; children?: Snippet; actions?: Snippet } = $props();
</script>

<header class="mx-auto flex w-full min-w-0 max-w-[820px] flex-col items-center gap-4 pb-6 pt-4 text-center" data-reveal>
	<p class="type-eyebrow">{eyebrow}</p>
	<h1 class="f5-h1 m-0 break-words text-balance">{title}</h1>
	{#if children}<div class="flex max-w-[60ch] min-w-0 flex-col items-center gap-3 text-[18px] leading-[1.45] text-text-2 [overflow-wrap:anywhere]">{@render children()}</div>{/if}
	{#if actions}<div class="f5-btn-group mt-2 justify-center">{@render actions()}</div>{/if}
</header>
