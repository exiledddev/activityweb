<script lang="ts">
	// Chaos mode stickers (see #lib/chaos.svelte.ts). Cut from an image made for the easter egg; files in static/chaos/.
	import { chaos } from '#lib/chaos.svelte.js';
	import '#lib/chaos.css';

	type Sticker = { src: string; cls: string; delay: number };
	const stickers: Sticker[] = [
		{ src: 'troll', cls: 'left-[-1vw] top-[84px] w-[clamp(110px,19vw,250px)] -rotate-6', delay: 0 },
		{ src: 'creeper', cls: 'right-0 top-[96px] w-[clamp(64px,9vw,120px)] rotate-3', delay: 60 },
		{ src: 'fire', cls: 'right-[13vw] top-[150px] w-[clamp(34px,4vw,54px)]', delay: 120 },
		{ src: 'crown', cls: 'left-[24vw] top-[140px] w-[clamp(30px,3.4vw,46px)] -rotate-12', delay: 140 },
		{ src: 'crown', cls: 'right-[24vw] top-[140px] w-[clamp(30px,3.4vw,46px)] rotate-12', delay: 160 },
		{ src: 'sheesh', cls: 'right-[0.5vw] top-[clamp(170px,22vw,250px)] w-[clamp(90px,12vw,150px)] -rotate-6', delay: 180 },
		{ src: 'fps', cls: 'left-[0.5vw] top-[clamp(330px,34vw,420px)] w-[clamp(105px,15vw,190px)] -rotate-6', delay: 220 },
		{ src: 'ultra', cls: 'right-[0.5vw] top-[clamp(330px,30vw,390px)] w-[clamp(100px,14vw,175px)] rotate-6', delay: 260 },
		{ src: 'pepe', cls: 'left-0 top-[clamp(760px,62vw,860px)] w-[clamp(130px,20vw,250px)]', delay: 300 },
		{ src: 'pc', cls: 'right-0 top-[clamp(740px,60vw,830px)] w-[clamp(110px,16vw,205px)]', delay: 340 }
	];
</script>

{#if chaos.on}
	<div class="chaos-layer" aria-hidden="true">
		{#each stickers as s, i (i)}
			<img src="/chaos/{s.src}.webp" alt="" class="chaos-sticker {s.cls}" style:animation-delay="{s.delay}ms, {s.delay + 300}ms" />
		{/each}
		<img src="/chaos/subscribe.webp" alt="" class="chaos-subscribe" />
	</div>
{/if}
