<script lang="ts">
	import LogoMark from './LogoMark.svelte';

	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import SearchIcon from '@lucide/svelte/icons/search';
	import MenuIcon from '@lucide/svelte/icons/menu';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import IconTip from './IconTip.svelte';
	import CommandPalette from './CommandPalette.svelte';
	import { home, nav, isActive } from './nav';
	import SunIcon from '@lucide/svelte/icons/sun';
	import MoonIcon from '@lucide/svelte/icons/moon';
	import { mode, setMode } from 'mode-watcher';
	import type { Overview } from '#lib/api.js';
	import { ago } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import Rich from '#lib/i18n/Rich.svelte';
	import LanguageSwitcher from './LanguageSwitcher.svelte';
	import OrbButton from '#lib/concept-ncf/OrbButton.svelte';

	// Website shell: a top bar with centred navigation, the page, and a footer.
	let { overview, children }: { overview: Overview | null; children: Snippet } = $props();

	let paletteOpen = $state(false);
	let menuOpen = $state(false);
	let now = $state(Date.now());
	$effect(() => {
		const t = setInterval(() => (now = Date.now()), 30_000);
		return () => clearInterval(t);
	});

	const isMac = typeof navigator !== 'undefined' && /Mac|iPhone|iPad/.test(navigator.platform);
	const sync = $derived(overview?.sync);
	const syncText = $derived.by(() => {
		if (!sync) return t('common.loading');
		if (__PREVIEW__) return t('shell.sync.preview');
		if (!sync.enabled) return t('shell.sync.off');
		const r = sync.lastRun;
		if (!r) return t('shell.sync.waiting');
		const failed = r.errors.length;
		const when = ago(r.finishedAt, now);
		return failed ? t('shell.sync.failed', { ago: when, failed, total: r.reposChecked }) : t('shell.sync.synced', { ago: when });
	});

	// Titles and labels are i18n keys.
	const footer = [
		{ title: 'shell.footer.buildsTitle', links: [{ href: '/', label: 'nav.overview' }, { href: '/builds', label: 'shell.footer.everyBuild' }, { href: '/review', label: 'nav.review' }, { href: '/activity', label: 'nav.activity' }] },
		{ title: 'shell.footer.toolsTitle', links: [{ href: '/compare', label: 'shell.compareBuilds' }, { href: '/estimate', label: 'shell.footer.willItRun' }] },
		{ title: 'shell.footer.aboutTitle', links: [{ href: '/method', label: 'nav.howScoringWorks' }, { href: 'https://github.com/exiledddev/activityweb', label: 'shell.footer.source' }] }
	];
</script>

<div class="nc-paper flex min-h-dvh flex-col">
	<!-- Concept/ncf top bar: logo, centred text links with a coral dot, the pill-and-orb button. -->
	<header class="relative z-40 py-[22px]">
		<div class="site-container flex items-center gap-3 phone:gap-6">
			<a href="/" class="flex shrink-0 items-center gap-2.5 text-text" aria-label={t('shell.home')}>
				<LogoMark class="nc-logo !h-[18px]" />
				<span class="wordmark">acti<span class="wordmark-vi">VI</span>ty</span>
			</a>
			<nav aria-label={t('nav.main')} class="nc-links mx-auto hidden items-center gap-[30px] text-[15px] font-medium min-[1000px]:flex">
				{#each nav as n (n.href)}
					{@const active = isActive(page.url.pathname, n.href)}
					<a href={n.href} aria-current={active ? 'page' : undefined} class="text-text">{t(n.key)}</a>
				{/each}
			</nav>
			<div class="ml-auto flex items-center gap-0.5 phone:gap-1 min-[1000px]:ml-0">
				<IconTip text={t('shell.searchTip', { shortcut: isMac ? '⌘K' : 'Ctrl+K' })}>
					{#snippet children(props)}
						<Button {...props} variant="ghost" size="icon" class="size-9 phone:size-[42px]" aria-label={t('shell.search')} onclick={() => (paletteOpen = true)}>
							<SearchIcon strokeWidth={1.8} />
						</Button>
					{/snippet}
				</IconTip>
				<IconTip text={t(mode.current === 'dark' ? 'shell.lightMode' : 'shell.darkMode')}>
					{#snippet children(props)}
						<Button
							{...props}
							variant="ghost"
							size="icon"
							class="size-9 phone:size-[42px]"
							aria-label={t(mode.current === 'dark' ? 'shell.switchToLight' : 'shell.switchToDark')}
							onclick={() => setMode(mode.current === 'dark' ? 'light' : 'dark')}
						>
							{#if mode.current === 'dark'}<SunIcon strokeWidth={1.8} />{:else}<MoonIcon strokeWidth={1.8} />{/if}
						</Button>
					{/snippet}
				</IconTip>
				<LanguageSwitcher />
				<span class="ml-2 hidden phone:inline-flex"><OrbButton href="/compare" small>{t('shell.compareBuilds')}</OrbButton></span>
				<Button variant="secondary" size="icon" class="ml-1 size-10 min-[1000px]:hidden" aria-label={t('shell.openMenu')} onclick={() => (menuOpen = true)}>
					<MenuIcon strokeWidth={2} />
				</Button>
			</div>
		</div>
	</header>

	<main class="flex-1">
		{@render children()}
	</main>

	<!-- Concept/ncf footer: hairline, logo and line, three link columns, then the small print. -->
	<footer class="pb-10 pt-20">
		<div class="site-container">
			<div class="grid grid-cols-2 gap-10 border-t border-line pt-10 md:grid-cols-[2fr_1fr_1fr_1fr]">
				<div class="col-span-2 flex flex-col gap-3.5 md:col-span-1">
					<a href="/" class="flex w-fit items-center gap-2.5 text-text">
						<LogoMark class="nc-logo !h-[16px]" />
						<span class="wordmark">acti<span class="wordmark-vi">VI</span>ty</span>
					</a>
					<p class="m-0 max-w-[320px] text-[15px] text-text-3">{t('shell.footer.tagline')}</p>
					{#if overview}
						<p class="m-0 text-[13px] text-text-3">
							<Rich k="shell.footer.statBuilds" params={{ count: overview.counts.builds }} boldClass="text-text" /> ·
							<Rich k="shell.footer.statRepos" params={{ count: overview.sync.trackedRepos }} boldClass="text-text" /> ·
							<Rich k="shell.footer.statChanges" params={{ count: overview.counts.eventsLast7d }} boldClass="text-text" />
						</p>
					{/if}
				</div>
				{#each footer as col (col.title)}
					<nav aria-label={t(col.title)} class="flex flex-col gap-2.5">
						<p class="type-group m-0">{t(col.title)}</p>
						{#each col.links as l (l.href)}
							<a
								href={l.href}
								target={l.href.startsWith('http') ? '_blank' : undefined}
								rel={l.href.startsWith('http') ? 'noopener noreferrer' : undefined}
								class="w-fit text-[15px] text-text transition-colors duration-200 hover:text-[var(--coral)]">{t(l.label)}</a
							>
						{/each}
					</nav>
				{/each}
			</div>
			<div class="mt-14 flex flex-wrap items-center justify-between gap-x-6 gap-y-1 text-[13px] text-text-3">
				<span>{t('shell.footer.copyright')}</span>
				<span>{t('shell.footer.legal')} <a href="mailto:legal@nativecompute.net" class="font-semibold text-text-2 transition-colors duration-150 hover:text-text">legal@nativecompute.net</a></span>
				<span>{syncText}</span>
			</div>
		</div>
	</footer>
</div>

<Dialog.Root bind:open={menuOpen}>
	<Dialog.Content size="sm" class="left-4 top-4 translate-x-0 translate-y-0" aria-label={t('shell.menu')}>
		<Dialog.Header><Dialog.Title>{t('shell.menu')}</Dialog.Title></Dialog.Header>
		<nav aria-label={t('nav.main')} class="flex flex-col gap-1 px-6 pb-6 pt-2">
			{#each [home, ...nav] as n (n.href)}
				{@const active = isActive(page.url.pathname, n.href)}
				<a
					href={n.href}
					aria-current={active ? 'page' : undefined}
					onclick={() => (menuOpen = false)}
					class="py-1.5 font-display text-[28px] font-bold transition-colors duration-150 {active ? 'text-[var(--coral)]' : 'text-text hover:text-[var(--coral)]'}">{t(n.key)}</a
				>
			{/each}
		</nav>
	</Dialog.Content>
</Dialog.Root>

<CommandPalette bind:open={paletteOpen} builds={overview?.builds ?? []} />
