<script lang="ts">
	import type { Snippet } from 'svelte';
	import { goo } from './shape.js';

	// Concept/ncf: the site's pill + orb button. The orb holds an arrow (go) or a down arrow (download).
	let {
		href,
		tone = 'dark',
		icon = 'arrow',
		small = false,
		class: className = '',
		label,
		children
	}: { href: string; tone?: 'dark' | 'light' | 'white'; icon?: 'arrow' | 'down'; small?: boolean; class?: string; label?: string; children: Snippet } = $props();
	const external = $derived(href.startsWith('http'));
</script>

<a
	{href}
	use:goo
	class="nc-btn nc-{tone} {small ? 'nc-sm' : ''} {className}"
	aria-label={label}
	target={external ? '_blank' : undefined}
	rel={external ? 'noopener noreferrer' : undefined}
>
	<span class="nc-pill">{@render children()}</span>
	<span class="nc-orb" aria-hidden="true">
		{#if icon === 'down'}
			<svg class="nc-down" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M12 4v12" /><path d="m6 11 6 6 6-6" /><path d="M5 20h14" /></svg>
		{:else}
			<svg viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2.2" stroke-linecap="round" stroke-linejoin="round"><path d="M7 17 17 7" /><path d="M8 7h9v9" /></svg>
		{/if}
	</span>
</a>
