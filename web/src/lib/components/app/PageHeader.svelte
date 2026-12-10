<script lang="ts">
	import type { Snippet } from 'svelte';
	import { fitWidth } from '#lib/concept-ncf/shape.js';

	// Concept/ncf page opening (the site's .phero): coral-dot eyebrow, one uppercase line sized to the
	// column, a lead paragraph, actions underneath. Left-aligned.
	// w-full matters: site-page is a flex column, so one long nowrap child (a penalty tag) could widen the page on phones.
	let { eyebrow, title, children, actions }: { eyebrow: string; title: string; children?: Snippet; actions?: Snippet } = $props();
</script>

<header class="flex w-full min-w-0 flex-col items-start gap-5 pb-6 pt-4 phone:pt-10" data-reveal>
	<p class="type-eyebrow">{eyebrow}</p>
	<h1 class="nc-fitw m-0 w-full break-words" use:fitWidth={[40, 132]}><span>{title}</span></h1>
	{#if children}<div class="flex max-w-[760px] min-w-0 flex-col items-start gap-2 text-[17px] leading-relaxed text-text-2 phone:text-[20px] [overflow-wrap:anywhere]">{@render children()}</div>{/if}
	{#if actions}<div class="mt-2 flex flex-wrap items-center gap-2.5">{@render actions()}</div>{/if}
</header>
