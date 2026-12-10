<script lang="ts">
	import '../app.css';
	// Concept: Liquid Glass skin (branch concept/lg). Remove this line to get the standard look back.
	import '../concept-lg.css';
	import fontUrl from '#lib/ncf-mesh/fonts/mona-sans-vf.woff2?url';
	import { ModeWatcher } from 'mode-watcher';
	import { invalidate } from '$app/navigation';
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { Toaster } from '#lib/components/ui/sonner/index.js';
	import AppShell from '#lib/components/app/AppShell.svelte';
	import type { LayoutProps } from './$types';

	let { data, children }: LayoutProps = $props();

	// Preview build uses hash routing: turn in-app links like /builds/x into #/builds/x.
	function previewLinks(e: MouseEvent) {
		if (!__PREVIEW__ || e.defaultPrevented || e.button !== 0 || e.metaKey || e.ctrlKey || e.shiftKey) return;
		const a = (e.target as Element).closest?.('a');
		const href = a?.getAttribute('href');
		if (!a || !href || !href.startsWith('/') || a.target) return;
		e.preventDefault();
		location.hash = '#' + href;
	}

	$effect(() => {
		if (!__PREVIEW__) return;
		document.addEventListener('click', previewLinks, true);
		return () => document.removeEventListener('click', previewLinks, true);
	});

	// Live refresh: values swap in place, no animation, no pulsing (knowledge/18).
	$effect(() => {
		const t = setInterval(() => invalidate('app:overview'), 60_000);
		return () => clearInterval(t);
	});
</script>

<svelte:head>
	<link rel="preload" href={fontUrl} as="font" type="font/woff2" crossorigin="anonymous" />
</svelte:head>

<ModeWatcher defaultMode="system" lightClassNames={['light']} darkClassNames={['dark']} />
<Tooltip.Provider delayDuration={300}>
	<AppShell overview={data.overview}>
		{@render children()}
	</AppShell>
</Tooltip.Provider>
<Toaster />
