<script lang="ts">
	import { t, richParts } from './index.svelte.js';

	// A translated string whose <b>…</b> parts render bold, styled by `boldClass`.
	let { k, params, boldClass = 'font-semibold text-text' }: { k: string; params?: Record<string, string | number>; boldClass?: string } = $props();
	const parts = $derived(richParts(t(k, params)));
</script>

{#each parts as p, i (i)}{#if p.bold}<b class={boldClass}>{p.text}</b>{:else}{p.text}{/if}{/each}
