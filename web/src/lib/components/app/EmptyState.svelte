<script lang="ts">
	import type { Snippet } from 'svelte';

	// Framework5 empty / error state: an emblem melted into a pill holding the title,
	// the line under it and the first action. tone: empty (neutral), warning, critical.
	let {
		title,
		body,
		icon,
		action,
		tone = 'empty',
		small = false
	}: { title: string; body: string; icon?: Snippet; action?: Snippet; tone?: 'empty' | 'warning' | 'critical'; small?: boolean } = $props();
</script>

<div class="f5-errorstate f5-errorstate--{tone} mx-auto {small ? 'f5-errorstate--sm' : ''}" role={tone === 'critical' ? 'alert' : tone === 'warning' ? 'status' : undefined}>
	<span class="f5-errorstate__icon" aria-hidden="true">{#if icon}{@render icon()}{:else}<span class="f5-icon">{tone === 'warning' ? 'priority_high' : tone === 'critical' ? 'close' : 'inbox'}</span>{/if}</span>
	<strong class="f5-errorstate__title">{title}</strong>
	<span class="f5-errorstate__text">{body}</span>
	{#if action}<div class="f5-errorstate__actions">{@render action()}</div>{/if}
</div>
