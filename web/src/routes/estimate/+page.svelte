<script lang="ts">
	import * as Card from '#lib/components/ui/card/index.js';
	import * as Select from '#lib/components/ui/select/index.js';
	import * as Tabs from '#lib/components/ui/tabs/index.js';
	import { Input } from '#lib/components/ui/input/index.js';
	import PageHeader from '#lib/components/app/PageHeader.svelte';
	import { reveal } from '#lib/components/app/motion.js';
	import { estimate, type Console, type Model } from '#lib/estimator.js';
	import type { PageProps } from './$types';
	import { t } from '#lib/i18n/index.svelte.js';

	let { data }: PageProps = $props();
	const m = $derived(data.model as Model | null);
	const builds = $derived((data.overview?.builds ?? []).filter((b) => m?.buildBaselines[b.id]));

	let buildId = $state('');
	let gpuId = $state('rtx5070ti');
	let cpuId = $state('');
	let ram = $state('32');
	let rt = $state('off');
	let consoleProfile = $state<Console>('series-s');
	let vram = $state<number | null | undefined>(undefined);

	$effect(() => {
		if (!buildId && builds[0]) buildId = builds[0].id;
		if (!cpuId && m) cpuId = m.cpus.find((c) => c.id === '7600x')?.id ?? m.cpus[Math.floor(m.cpus.length / 2)].id;
	});

	const gpu = $derived(m?.gpus.find((g) => g.id === gpuId));
	const cpu = $derived(m?.cpus.find((c) => c.id === cpuId));
	const vramGb = $derived(Math.min(64, Math.max(1, Math.round(vram ?? gpu?.defaultVram ?? 8))));
	const est = $derived(m && gpu && cpu && buildId ? estimate(m, buildId, gpu, cpu, Number(ram), vramGb, rt === 'on', consoleProfile) : null);
	const build = $derived(builds.find((b) => b.id === buildId));
	const cpuGroups = $derived([...new Set(m?.cpus.map((c) => c.group) ?? [])]);

	$effect(() => {
		if (gpu && vram === undefined) vram = gpu.defaultVram;
	});

	// The field is null while it is empty; leaving it empty goes back to the card's usual amount.
	function normalizeVram() {
		vram = vramGb;
	}
</script>

<svelte:head><title>{t('estimate.title')} · actiVIty</title></svelte:head>

<div use:reveal class="site-container site-page">
	<PageHeader eyebrow={t('estimate.eyebrow')} title={t('estimate.heading')}>
		{t('estimate.intro')}
	</PageHeader>

	{#if data.error || !m}
		<p class="m-0 text-center text-danger-hi">{data.error ?? t('estimate.loadError')}</p>
	{:else}
		<div class="mx-auto grid w-full max-w-[1000px] grid-cols-1 gap-[18px] lg:grid-cols-[340px_minmax(0,1fr)]">
			<Card.Root class="self-start" data-reveal title={t('estimate.setup')}>
				<label class="flex flex-col gap-1.5">
					<span class="f5-label">{t('estimate.build')}</span>
					<Select.Root type="single" bind:value={buildId}>
						<Select.Trigger><span>{build?.name ?? t('common.pickBuild')}</span></Select.Trigger>
						<Select.Content>
							{#each builds as b (b.id)}<Select.Item value={b.id} label={b.name} />{/each}
						</Select.Content>
					</Select.Root>
					<span class="font-ui text-[13px] text-text-3">{t('estimate.buildHint')}</span>
				</label>
				<label class="flex flex-col gap-1.5">
					<span class="f5-label">{t('estimate.gpu')}</span>
					<Select.Root type="single" bind:value={gpuId} onValueChange={() => (vram = undefined)}>
						<Select.Trigger><span>{gpu?.name}</span></Select.Trigger>
						<Select.Content>
							{#each m.gpus as g (g.id)}<Select.Item value={g.id} label={g.name} />{/each}
						</Select.Content>
					</Select.Root>
				</label>
				<label class="flex flex-col gap-1.5">
					<span class="f5-label">{t('estimate.cpu')}</span>
					<Select.Root type="single" bind:value={cpuId}>
						<Select.Trigger><span>{cpu?.name}</span></Select.Trigger>
						<Select.Content>
							{#each cpuGroups as grp (grp)}
								{#each m.cpus.filter((c) => c.group === grp) as c (c.id)}<Select.Item value={c.id} label={c.name} />{/each}
							{/each}
						</Select.Content>
					</Select.Root>
				</label>
				<div class="flex flex-col gap-1.5">
					<span class="f5-label">{t('estimate.ram')}</span>
					<Tabs.Root bind:value={ram}>
						<Tabs.List class="flex w-full">
							{#each ['8', '16', '32', '64'] as r (r)}<Tabs.Trigger value={r} class="flex-1 max-phone:!px-2">{t('common.gb', { value: r })}</Tabs.Trigger>{/each}
						</Tabs.List>
					</Tabs.Root>
				</div>
				<div class="flex flex-col gap-1.5">
					<span class="f5-label">{t('estimate.console')}</span>
					<Tabs.Root bind:value={consoleProfile}>
						<Tabs.List class="flex w-full">
							<Tabs.Trigger value="series-s" class="flex-1">{t('build.console.series-s')}</Tabs.Trigger>
							<Tabs.Trigger value="series-x" class="flex-1">{t('build.console.series-x')}</Tabs.Trigger>
						</Tabs.List>
					</Tabs.Root>
					<span class="font-ui text-[13px] text-text-3">{t('estimate.consoleHint')}</span>
				</div>
				<div class="flex flex-col gap-1.5">
					<span class="f5-label">{t('estimate.rt')}</span>
					<Tabs.Root bind:value={rt}>
						<Tabs.List class="flex w-full">
							<Tabs.Trigger value="off" class="flex-1">{t('estimate.off')}</Tabs.Trigger>
							<Tabs.Trigger value="on" class="flex-1">{t('estimate.on')}</Tabs.Trigger>
						</Tabs.List>
					</Tabs.Root>
				</div>
				<label class="flex flex-col gap-1.5">
					<span class="f5-label">{t('estimate.vram')}</span>
					<Input type="number" bind:value={vram} min="1" max="64" step="1" onblur={normalizeVram} aria-describedby="estimate-vram-hint" />
					<span id="estimate-vram-hint" class="font-ui text-[13px] text-text-3">{t('estimate.vramHint')}</span>
				</label>
			</Card.Root>

			{#if est && build}
				<div class="flex min-w-0 flex-col gap-[18px]">
					<Card.Root data-reveal>
						<p class="type-eyebrow">{t(est.kind === 'measured' ? 'estimate.measured' : 'estimate.projection')}</p>
						{#if est.measuredFps !== null}
							<p class="type-number m-0 mt-1">{t('common.fps', { value: est.measuredFps })}</p>
							<p class="m-0 text-text-2">{t('estimate.measuredBody', { build: build.name, gpu: gpu?.name ?? '' })}</p>
							<p class="m-0 text-[13px] text-text-3">{t('estimate.wouldGuess', { low: est.low, high: est.high })}</p>
							{#if gpu && vramGb !== gpu.defaultVram}
								<p class="m-0 text-[13px] text-text-3">{t('estimate.measuredVramNote')}</p>
							{/if}
						{:else}
							<p class="type-number m-0 mt-1">{t('common.fpsRange', { low: est.low, high: est.high })}</p>
							<p class="m-0 text-text-2">
								{t('estimate.projectedBody', { build: build.name, low: est.onePercent })}
							</p>
						{/if}
						<p class="m-0 text-[13px] text-text-3">{t(`estimate.basis.${est.basis}`)}</p>
						<div class="mesh-bar mt-2 [&>span]:!bg-signal" role="progressbar" aria-label={t('estimate.barLabel')} aria-valuemin={0} aria-valuemax={30} aria-valuenow={Math.min(30, est.measuredFps ?? est.avg)}>
							<span style:width="{Math.min(100, ((est.measuredFps ?? est.avg) / 30) * 100)}%"></span>
						</div>
						<p class="m-0 font-ui text-[13px] text-text-3">{t('estimate.barNote')}</p>
					</Card.Root>
					<Card.Root data-reveal title={t('estimate.factorsTitle')}>
						<div class="flex flex-col">
							{#each est.factors as f (f.label)}
								<div class="grid grid-cols-[minmax(0,1fr)_auto] gap-x-4 border-b border-line py-2.5 last:border-0">
									<span class="text-[14px] font-semibold">{f.label}</span>
									<span class="text-right text-[14px] font-semibold tabular-nums">×{f.value.toFixed(2)}</span>
									<span class="col-span-2 font-ui text-[13px] text-text-3">{f.why}</span>
								</div>
							{/each}
						</div>
						<p class="m-0 font-ui text-[13px] text-text-3">
							{t('estimate.factorsNote')}
						</p>
					</Card.Root>
				</div>
			{/if}
		</div>
	{/if}
</div>
