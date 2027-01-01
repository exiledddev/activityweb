<script lang="ts">
	import LogoMark from './LogoMark.svelte';
	import ChaosLayer from './ChaosLayer.svelte';
	import Icon from './Icon.svelte';
	import { Button } from '#lib/components/ui/button/index.js';

	import type { Snippet } from 'svelte';
	import { page } from '$app/state';
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import CommandPalette from './CommandPalette.svelte';
	import { home, nav, isActive } from './nav';
	import type { Overview } from '#lib/api.js';
	import { ago } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import Rich from '#lib/i18n/Rich.svelte';
	import LanguageSwitcher from './LanguageSwitcher.svelte';
	import AccentSwitcher from './AccentSwitcher.svelte';

	// Headless Framework5 shell: nothing pinned to the top. The page opens with a corner
	// row in the flow (wordmark left, breadcrumbs right); the floating glass navbar at the
	// bottom is the only navigation; the footer closes the page.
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

	// Navbar: every page on wide screens; on phones the first four plus search and "more"
	// (the rest open in the menu sheet), so the bar keeps 44px+ targets at 390px.
	const phoneHidden = new Set(['/review', '/estimate', '/method']);

	// Breadcrumbs: Home › section › build. The build's name comes from the overview.
	const crumbs = $derived.by(() => {
		const path = page.url.pathname;
		const section = nav.find((n) => isActive(path, n.href));
		const list: { href?: string; label: string }[] = [{ href: '/', label: t(home.key) }];
		if (section) {
			const parts = path.slice(section.href.length).split('/').filter(Boolean);
			list.push({ href: parts.length ? section.href : undefined, label: t(section.key) });
			if (parts.length) {
				const id = decodeURIComponent(parts[0]);
				list.push({ label: overview?.builds.find((b) => b.id === id)?.name ?? id });
			}
		} else if (path === '/') {
			list[0].href = undefined;
		}
		return { list, icon: section?.icon ?? home.icon };
	});

	const credit = $derived(t('shell.builtOn').split('Framework5'));

	// Titles and labels are i18n keys.
	const footer = [
		{ title: 'shell.footer.buildsTitle', links: [{ href: '/', label: 'nav.overview' }, { href: '/builds', label: 'shell.footer.everyBuild' }, { href: '/review', label: 'nav.review' }, { href: '/activity', label: 'nav.activity' }] },
		{ title: 'shell.footer.toolsTitle', links: [{ href: '/compare', label: 'shell.compareBuilds' }, { href: '/estimate', label: 'shell.footer.willItRun' }] },
		{ title: 'shell.footer.aboutTitle', links: [{ href: '/method', label: 'nav.howScoringWorks' }, { href: 'https://github.com/exiledddev/activityweb', label: 'shell.footer.source' }] }
	];
</script>

<ChaosLayer />

<div class="flex min-h-[calc(100dvh-180px)] flex-col">
	<div class="-mt-4 flex justify-center px-4 pb-4">
		<Button href="https://nativecompute.net/framework5" target="_blank" rel="noopener" variant="secondary" size="sm" icon="open_in_new" iconEnd class="credit-btn" aria-label={t('shell.builtOn')}>{#each credit as part, i (i)}{#if i}<span class="credit-logo"></span>{/if}{#if part.trim()}<span>{part.trim()}</span>{/if}{/each}</Button>
	</div>

	<!-- Corner row: in the flow, scrolls away (headless) -->
	<div class="site-container f5-corners !pt-0">
		<a href="/" class="flex shrink-0 items-center gap-2.5 rounded-full py-2 pr-2" aria-label={t('shell.home')}>
			<LogoMark />
			<span class="wordmark">acti<span class="wordmark-vi">VI</span>ty</span>
		</a>
		<div class="ml-auto flex min-w-0 items-center gap-2">
			<LanguageSwitcher />
			<AccentSwitcher />
			<nav class="f5-crumbs hidden phone:inline-flex" aria-label={t('shell.breadcrumb')}>
				<ol class="f5-crumbs__list">
					{#each crumbs.list as c, i (i)}
						<li>
							{#if c.href}<a href={c.href}>{c.label}</a>{:else}<span aria-current="page">{c.label}</span>{/if}
						</li>
					{/each}
				</ol>
				<span class="f5-crumbs__icon" aria-hidden="true"><span class="f5-icon">{crumbs.icon}</span></span>
			</nav>
		</div>
	</div>

	<main id="main" class="flex-1">
		{@render children()}
	</main>
</div>

<!-- Footer: the last widget on the page, flush (no inset) -->
<footer class="site-container pb-6">
	<div class="f5-widget f5-widget--flush">
		<div class="grid grid-cols-2 gap-8 md:grid-cols-[minmax(0,2fr)_repeat(3,minmax(0,1fr))]">
			<div class="col-span-2 flex flex-col gap-3 md:col-span-1">
				<a href="/" class="flex w-fit items-center gap-2.5">
					<LogoMark />
					<span class="wordmark">acti<span class="wordmark-vi">VI</span>ty</span>
				</a>
				<p class="m-0 max-w-[36ch] text-text-2">{t('shell.footer.tagline')}</p>
				{#if overview}
					<p class="m-0 font-ui text-[13px] text-text-3">
						<Rich k="shell.footer.statBuilds" params={{ count: overview.counts.builds }} boldClass="text-text" /> ·
						<Rich k="shell.footer.statRepos" params={{ count: overview.sync.trackedRepos }} boldClass="text-text" /> ·
						<Rich k="shell.footer.statChanges" params={{ count: overview.counts.eventsLast7d }} boldClass="text-text" />
					</p>
				{/if}
			</div>
			{#each footer as col (col.title)}
				<div class="flex flex-col gap-2.5">
					<p class="type-group m-0">{t(col.title)}</p>
					{#each col.links as l (l.href)}
						<a
							href={l.href}
							target={l.href.startsWith('http') ? '_blank' : undefined}
							rel={l.href.startsWith('http') ? 'noopener noreferrer' : undefined}
							class="w-fit text-text-2 transition-colors duration-150 hover:text-text">{t(l.label)}</a
						>
					{/each}
				</div>
			{/each}
		</div>
		<hr class="f5-divider !my-0" />
		<div class="flex flex-wrap items-center justify-between gap-x-6 gap-y-1 font-ui text-[13px] text-text-3">
			<span>{t('shell.footer.copyright')}</span>
			<span>{t('shell.footer.legal')} <a href="mailto:legal@nativecompute.net" class="font-semibold text-text-2 transition-colors duration-150 hover:text-text">legal@nativecompute.net</a></span>
			<span>{syncText}</span>
		</div>
	</div>
</footer>

<!-- The only navigation: Framework5's floating glass navbar -->
<nav class="f5-navbar" aria-label={t('nav.main')}>
	{#each [home, ...nav] as n (n.href)}
		{@const active = isActive(page.url.pathname, n.href)}
		<a class="f5-navbar__item {phoneHidden.has(n.href) ? 'f5-hide-below-md' : ''}" href={n.href} aria-current={active ? 'page' : undefined}>
			<span class="f5-navbar__label">{t(n.key)}</span>
			<span class="f5-icon" aria-hidden="true">{n.icon}</span>
		</a>
	{/each}
	<span class="f5-navbar__sep"></span>
	<button type="button" class="f5-navbar__item" onclick={() => (paletteOpen = true)} aria-keyshortcuts={isMac ? 'Meta+K' : 'Control+K'}>
		<span class="f5-navbar__label">{t('shell.searchTip', { shortcut: isMac ? '⌘K' : 'Ctrl+K' })}</span>
		<span class="f5-icon" aria-hidden="true">search</span>
	</button>
	<button type="button" class="f5-navbar__item f5-only-below-md" onclick={() => (menuOpen = true)}>
		<span class="f5-navbar__label">{t('shell.menu')}</span>
		<span class="f5-icon" aria-hidden="true">more_horiz</span>
	</button>
</nav>

<Dialog.Root bind:open={menuOpen}>
	<Dialog.Content size="sm" class="[--f5-r:36px] max-phone:!bottom-[120px] max-phone:!top-4 max-phone:!max-h-[calc(100dvh-136px)]" aria-label={t('shell.menu')}>
		<Dialog.Header><Dialog.Title>{t('shell.menu')}</Dialog.Title></Dialog.Header>
		<Dialog.Body class="!gap-0.5 !p-1.5">
			<nav aria-label={t('nav.main')} class="flex flex-col gap-0.5">
				{#each [home, ...nav] as n (n.href)}
					{@const active = isActive(page.url.pathname, n.href)}
					<a
						href={n.href}
						aria-current={active ? 'page' : undefined}
						onclick={() => (menuOpen = false)}
						class="flex h-11 items-center gap-3 rounded-[22px] px-4 text-[16px] font-semibold transition-colors duration-150 {active
							? 'bg-signal text-ink'
							: 'text-text-2 hover:bg-hover hover:text-text'}"><Icon name={n.icon} size={22} />{t(n.key)}</a
					>
				{/each}
			</nav>
		</Dialog.Body>
	</Dialog.Content>
</Dialog.Root>

<CommandPalette bind:open={paletteOpen} builds={overview?.builds ?? []} />
