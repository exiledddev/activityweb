// Easter egg: Whiplash has no public source, so its "Source" button switches the site into chaos
// mode instead (neon, stickers, memes). Nothing is stored: the next page load is back to normal.
// Styles live in lib/chaos.css (all under html.chaos), stickers in components/app/ChaosLayer.svelte.

export const CHAOS_BUILD = 'whiplash';

export const chaos = $state({ on: false });

export function startChaos() {
	chaos.on = true;
	document.documentElement.classList.add('chaos');
	const still = matchMedia('(prefers-reduced-motion: reduce)').matches;
	window.scrollTo({ top: 0, behavior: still ? 'auto' : 'smooth' });
}
