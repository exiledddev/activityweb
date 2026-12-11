<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import Facts from '#lib/components/app/Facts.svelte';
	import { Button } from '#lib/components/ui/button/index.js';
	import { reveal } from '#lib/components/app/motion.js';
	import { num } from '#lib/format.js';
	import type { PageProps } from './$types';
	import { t } from '#lib/i18n/index.svelte.js';
	import { Table } from '#lib/components/ui/table/index.js';
	import benchConfig from '#lib/data/bench-config.json';

	type ConfigRow = { setting: string; s: string; x: string; console?: string };
	const configGroups: [string, ConfigRow[]][] = [
		['build', benchConfig.build],
		['game', benchConfig.game]
	];

	let { data }: PageProps = $props();
	let whyOpen = $state(false);
	const kitRows = ['settings', 'render', 'shortcuts', 'cap', 'run', 'pc', 'fidelity', 'stability', 'score'];
	const whyItems = [1, 2, 3, 4, 5, 6];
	const m = $derived(data.method);
	const o = $derived(data.overview);
	const disagreements = $derived(
		(o?.builds ?? [])
			.filter((b) => b.score?.value !== null && b.score?.value !== undefined && b.reportedScore !== null)
			.map((b) => ({ b, diff: (b.score!.value ?? 0) - (b.reportedScore ?? 0) }))
			.sort((x, y) => Math.abs(y.diff) - Math.abs(x.diff))
			.slice(0, 5)
	);
</script>

<svelte:head><title>{t('method.title')} · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<div class="mx-auto flex w-full max-w-[880px] flex-col gap-[18px]">
		<PageHeader eyebrow={t('method.eyebrow')} title={t('method.title')}>
			{t('method.intro')}
			{#snippet actions()}
				<Button variant="secondary" onclick={() => (whyOpen = true)}>{t('method.why.button')}</Button>
			{/snippet}
		</PageHeader>
	</div>

	{#if !m}
		<p class="m-0 text-center text-danger-hi">{data.error}</p>
	{:else}
		<!-- The five parts: feature columns -->
		<section class="flex flex-col gap-[18px]" aria-labelledby="parts-heading">
			{@render sectionHead('parts-heading', t('method.partsTitle'), t('method.partsIntro'))}
			<div class="grid grid-cols-1 gap-[18px] sm:grid-cols-2 lg:grid-cols-5">
				{#each m.weights as w (w.key)}
					<Card.Root data-reveal>
						<p class="type-eyebrow">{t(`score.parts.${w.key}.label`)}</p>
						<p class="type-number m-0 mt-1">{Math.round(w.weight * 100)}%</p>
						<div class="mesh-bar" role="progressbar" aria-label={t('method.weightLabel', { label: t(`score.parts.${w.key}.label`) })} aria-valuemin={0} aria-valuemax={100} aria-valuenow={w.weight * 100}>
							<span style:width="{w.weight * 100}%"></span>
						</div>
						<p class="m-0 text-[13px] text-text-2">{t(`score.parts.${w.key}.how`, { target: m.targetFps, minFrames: num(m.minFramesForPacing) })}</p>
					</Card.Root>
				{/each}
			</div>
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="together-heading">
			{@render sectionHead('together-heading', t('method.togetherTitle'), t('method.togetherIntro'))}
			<div class="grid grid-cols-1 gap-[18px] md:grid-cols-2">
				<Card.Root data-reveal>
					<Card.Title>{t('method.onlyMeasured')}</Card.Title>
					<p class="m-0 text-text-2">
						{t('method.onlyMeasuredBody')}
					</p>
					<p class="m-0 text-text-2">
						{t('method.minCoverage', { pct: Math.round(m.minimumCoverage * 100) })}
					</p>
				</Card.Root>
				<Card.Root data-reveal>
					<Card.Title>{t('method.labelled')}</Card.Title>
					<Facts
						items={[
							[t('format.basis.measured'), t('method.measuredHow')],
							[t('format.basis.rated'), t('method.ratedHow')],
							[t('format.basis.reported'), t('method.reportedHow')],
							[t('common.notMeasured'), t('method.notMeasuredHow')]
						]}
					/>
				</Card.Root>
			</div>
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="fair-heading">
			{@render sectionHead('fair-heading', t('method.fair.title'), t('method.fair.intro'))}
			<div class="grid grid-cols-1 gap-[18px] md:grid-cols-2">
				{#each [['run', 6], ['penalties', 8], ['stability', 3], ['estimates', 5]] as [key, n] (key)}
					<Card.Root data-reveal>
						<Card.Title>{t(`method.fair.${key}.title`)}</Card.Title>
						<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
							{#each Array.from({ length: Number(n) }, (_, i) => i + 1) as i (i)}<li>{t(`method.fair.${key}.${i}`)}</li>{/each}
						</ul>
					</Card.Root>
				{/each}
			</div>
		</section>

		<section id="bench-config" class="mx-auto mt-10 flex w-full max-w-[880px] scroll-mt-24 flex-col gap-[18px]" aria-labelledby="bench-config-heading">
			{@render sectionHead('bench-config-heading', t('method.benchConfig.title'), t('method.benchConfig.intro'))}
			{#each configGroups as [key, rows] (key)}
				<Card.Root data-reveal>
					<Card.Title>{t(`method.benchConfig.${key}`)}</Card.Title>
					<Table>
						<thead>
							<tr>
								<th>{t('method.benchConfig.setting')}</th>
								<th>{t('method.benchConfig.seriesS')}</th>
								<th>{t('method.benchConfig.seriesX')}</th>
							</tr>
						</thead>
						<tbody>
							{#each rows as r (r.setting)}
								<tr>
									<td>{r.setting}</td>
									<td>{r.s}{#if r.console}<span class="text-text-3"> {t('method.benchConfig.console', { value: r.console })}</span>{/if}</td>
									<td>{r.x}{#if r.console}<span class="text-text-3"> {t('method.benchConfig.console', { value: r.console })}</span>{/if}</td>
								</tr>
							{/each}
						</tbody>
					</Table>
				</Card.Root>
			{/each}
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="confidence-heading">
			{@render sectionHead('confidence-heading', t('method.confidenceTitle'), t('method.confidenceIntro'))}
			<div class="grid grid-cols-1 gap-[18px] md:grid-cols-3">
				{#each ['high', 'medium', 'low'] as level (level)}
					<Card.Root data-reveal>
						<p class="type-tile-title m-0">{t(`method.confidence.${level}.label`)}</p>
						<p class="m-0 text-[13px] text-text-2">{t(`method.confidence.${level}.text`, { minFrames: num(m.minFramesForPacing) })}</p>
					</Card.Root>
				{/each}
			</div>
			<p class="m-0 text-center text-[13px] text-text-2" data-reveal>
				{t('method.pacingNote', { minFrames: num(m.minFramesForPacing), gpu: m.referenceGpu })}
			</p>
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="disagree-heading">
			{@render sectionHead('disagree-heading', t('method.disagreeTitle'), t('method.disagreeIntro'))}
			<Card.Root data-reveal>
				<Facts
					items={disagreements.map(({ b, diff }) => [
						b.name,
						t('method.disagreeRow', { here: b.score?.value ?? '–', old: b.reportedScore ?? '–', diff: `${diff > 0 ? '+' : '−'}${Math.abs(diff)}` })
					])}
				/>
			</Card.Root>
		</section>

		<section class="mx-auto mt-10 flex w-full max-w-[880px] flex-col gap-[18px]" aria-labelledby="sources-heading">
			{@render sectionHead('sources-heading', t('method.sourcesTitle'), t('method.sourcesIntro'))}
			<div class="grid grid-cols-1 gap-[18px] md:grid-cols-2">
				<Card.Root data-reveal>
					<Card.Title>{t('method.historyTitle')}</Card.Title>
					<p class="m-0 text-text-2">
						{t('method.historyBody')}
					</p>
				</Card.Root>
				<Card.Root data-reveal>
					<Card.Title>{t('method.repoTitle')}</Card.Title>
					<p class="m-0 text-text-2">
						{t('method.repoBody')}
					</p>
				</Card.Root>
				<Card.Root data-reveal>
					<Card.Title>{t('method.droppedTitle')}</Card.Title>
					<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5 text-text-2">
						<li>{t('method.dropped1')}</li>
						<li>{t('method.dropped2')}</li>
						<li>{t('method.dropped3')}</li>
					</ul>
				</Card.Root>
			</div>
		</section>

		<!-- Closing call to action -->
		<section class="mx-auto mt-12 flex w-full max-w-[880px] flex-col items-center gap-4 rounded-lg border border-line bg-panel px-6 py-12 text-center" data-reveal>
			<h2 class="type-title m-0 text-[30px]">{t('method.ctaTitle')}</h2>
			<p class="m-0 max-w-[52ch] text-[15px] text-text-2">{t('method.ctaBody')}</p>
			<Button href="/builds" size="lg">{t('method.ctaButton')}</Button>
		</section>
	{/if}
</div>

<Dialog.Root bind:open={whyOpen}>
	<Dialog.Content size="wide">
		<Dialog.Header>
			<Dialog.Title>{t('method.why.title')}</Dialog.Title>
		</Dialog.Header>
		<div class="flex max-h-[70vh] flex-col gap-4 overflow-auto p-5 text-text-2">
			<p class="m-0">{t('method.why.intro')}</p>
			<h3 class="type-tile-title m-0 text-text">{t('method.why.whyTitle')}</h3>
			<ul class="m-0 flex list-disc flex-col gap-1.5 pl-5">
				{#each whyItems as i (i)}<li>{t(`method.why.why.${i}`)}</li>{/each}
			</ul>
			<p class="m-0 text-[14px]">{t('method.why.example')}</p>
			<h3 class="type-tile-title m-0 text-text">{t('method.why.kitTitle')}</h3>
			<div class="grid grid-cols-[minmax(0,0.8fr)_minmax(0,1fr)_minmax(0,1fr)] text-[13px]">
				<span class="border-b border-line py-2 pr-3 font-semibold text-text"></span>
				<span class="border-b border-line py-2 pr-3 font-semibold text-text">{t('method.why.oldKit')}</span>
				<span class="border-b border-line py-2 font-semibold text-text">{t('method.why.newKit')}</span>
				{#each kitRows as r (r)}
					<span class="border-b border-line py-2 pr-3 font-semibold text-text">{t(`method.why.rows.${r}.label`)}</span>
					<span class="border-b border-line py-2 pr-3">{t(`method.why.rows.${r}.old`)}</span>
					<span class="border-b border-line py-2">{t(`method.why.rows.${r}.new`)}</span>
				{/each}
			</div>
			<p class="m-0 text-[13px] text-text-3">{t('method.why.outro')}</p>
		</div>
		<Dialog.Footer>
			<Button variant="ghost" href="#fair-heading" onclick={() => (whyOpen = false)}>{t('method.why.more')}</Button>
			<Button variant="secondary" onclick={() => (whyOpen = false)}>{t('common.close')}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>

{#snippet sectionHead(id: string, title: string, intro: string)}
	<div class="mx-auto flex w-full max-w-[640px] flex-col items-center [overflow-wrap:anywhere] gap-2 text-center" data-reveal>
		<h2 {id} class="type-title m-0 text-[28px]">{title}</h2>
		<p class="m-0 text-[15px] text-text-2">{intro}</p>
	</div>
{/snippet}
