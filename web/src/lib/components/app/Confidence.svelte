<script lang="ts">
	import * as Tooltip from '#lib/components/ui/tooltip/index.js';
	import { confidenceLabel } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import type { Score } from '#lib/api.js';

	// Confidence in words, never a coloured dot (R-070).
	let { score }: { score: Score | null } = $props();
	const tip = $derived(
		score?.parts.length
			? t('score.confidenceTip', {
					coverage: Math.round(score.coverage * 100),
					missing: score.parts.filter((p) => p.value === null).map((p) => t(`score.parts.${p.key}.label`)).join(', ') || t('score.nothing')
				})
			: t('score.noScoreTip')
	);
</script>

<Tooltip.Root>
	<Tooltip.Trigger class="w-fit cursor-help text-left font-ui text-[13px] text-text-3 underline decoration-line-strong decoration-dotted underline-offset-4">
		{score?.parts.length ? confidenceLabel(score.confidence) : t('score.noScore')}
	</Tooltip.Trigger>
	<Tooltip.Content>{tip}</Tooltip.Content>
</Tooltip.Root>
