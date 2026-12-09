<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	let { value, label, class: className = '' }: { value: number | null; label?: string; class?: string } = $props();

	// Five equal segments; segment i covers (i-1)*20..i*20 and fills by how much of that range the score reaches.
	const fills = $derived(
		[0, 1, 2, 3, 4].map((i) => (value === null ? 0 : Math.max(0, Math.min(1, (value - i * 20) / 20))))
	);
</script>

<div
	class="score-bar {className}"
	role="progressbar"
	aria-label={label ?? t('score.barLabel')}
	aria-valuemin={0}
	aria-valuemax={100}
	aria-valuenow={value ?? undefined}
	aria-valuetext={value === null ? t('common.notMeasured') : t('score.barValue', { value })}
>
	{#each fills as fill, i (i)}
		<span class="seg"><span class="fill" style:background="var(--score-{i + 1})" style:transform="scaleX({fill})"></span></span>
	{/each}
</div>

<style>
	.score-bar {
		display: flex;
		gap: 3px;
		height: 8px;
	}
	.seg {
		flex: 1 1 0;
		min-width: 0;
		border-radius: 999px;
		background: var(--sunken);
		overflow: hidden;
	}
	.fill {
		display: block;
		height: 100%;
		transform-origin: left center;
		transition: transform 200ms ease-out;
	}
	@media (prefers-reduced-motion: reduce) {
		.fill {
			transition: none;
		}
	}
</style>
