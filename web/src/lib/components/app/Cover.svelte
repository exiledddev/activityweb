<script lang="ts">
	import { coverClass } from '#lib/ncf-mesh/mesh.js';
	import { initials } from '#lib/format.js';

	let {
		id,
		name,
		icons = [],
		class: className = '',
		cutout = false
	}: { id: string; name: string; icons?: string[]; class?: string; cutout?: boolean } = $props();

	// Try each icon in turn; fall back to the letter tile when none load.
	let failed = $state(0);
	const src = $derived(icons[failed]);
	const size = $derived(className.includes('!h-') ? '' : '!h-10 !w-10');
	const cut = $derived(cutout ? 'cover-cutout' : '');
</script>

{#if src}
	<span class="mesh-cover {size} overflow-hidden border border-line-strong bg-panel-2 {cut} {className}" aria-hidden="true">
		<img {src} alt="" loading="lazy" decoding="async" referrerpolicy="no-referrer" class="h-full w-full object-cover" onerror={() => failed++} />
	</span>
{:else}
	<span class="{coverClass(id)} {size} border border-line-strong {cut} {className}" aria-hidden="true"><span>{initials(name)}</span></span>
{/if}

<style>
	/* Eclipse cutout: hide a circle at the bottom-right corner where BuildRow's rank badge sits,
	   a --rank-gap wider than the badge so a thin ring of page shows around it. The vars come
	   from BuildRow's .rank-avatar wrapper; the fallbacks match its defaults. */
	.cover-cutout {
		--cut-c: calc(100% - var(--rank-size, 18px) / 2 + var(--rank-overhang, 4px));
		--cut-r: calc(var(--rank-size, 18px) / 2 + var(--rank-gap, 2px));
		-webkit-mask-image: radial-gradient(circle at var(--cut-c) var(--cut-c), transparent var(--cut-r), black calc(var(--cut-r) + 0.5px));
		mask-image: radial-gradient(circle at var(--cut-c) var(--cut-c), transparent var(--cut-r), black calc(var(--cut-r) + 0.5px));
	}
</style>
