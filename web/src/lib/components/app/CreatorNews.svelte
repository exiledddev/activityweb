<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { onMount } from 'svelte';
	const mode = { current: 'dark' as const }; // Framework5 is dark only
	import { api } from '#lib/api.js';
	import { ago } from '#lib/format.js';
	import { t } from '#lib/i18n/index.svelte.js';
	import CreatorChip from './CreatorChip.svelte';

	interface Post {
		id: string;
		handle: string;
		name: string;
		avatarUrl: string | null;
		text: string;
		createdAt: string;
		url: string;
		likes: number;
		reposts: number;
		replies: number;
	}
	interface Pin {
		id: string;
		handle: string;
		url: string;
	}
	interface NewsFeed {
		enabled: boolean;
		handles: string[];
		posts: Post[];
		pinned?: Pin[];
	}

	const fallbackHandles = ['nathanRdev', 'tlafinas'];

	// null = loading. Then, in order: posts read through the X API, posts an editor pinned (shown with
	// X's single-post embed, which works for logged-out visitors), or plain follow cards. X's profile
	// timeline embed is not used: it shows nothing to visitors who aren't signed in to X.
	let feed = $state<NewsFeed | null>(null);
	let embedHost = $state<HTMLElement | null>(null);
	let embedsFailed = $state(false);

	const handles = $derived(feed?.handles?.length ? feed.handles : fallbackHandles);
	const native = $derived(!!feed?.enabled && feed.posts.length > 0);
	const pins = $derived(native ? [] : (feed?.pinned ?? []).slice(0, 6));

	onMount(() => {
		api<NewsFeed>(fetch, '/news')
			.then((f) => (feed = f))
			.catch(() => (feed = { enabled: false, handles: fallbackHandles, posts: [] }));
	});

	// X's widget script turns each pinned post's blockquote into an embedded post.
	function loadWidgets(host: HTMLElement) {
		const w = window as unknown as { twttr?: { widgets?: { load: (el?: HTMLElement) => void } } };
		if (w.twttr?.widgets) {
			w.twttr.widgets.load(host);
		} else if (!document.getElementById('x-widgets')) {
			const s = document.createElement('script');
			s.id = 'x-widgets';
			s.async = true;
			s.src = 'https://platform.twitter.com/widgets.js';
			s.onerror = () => (embedsFailed = true);
			document.head.appendChild(s);
		}
		// If nothing rendered (blocked script, privacy extension, X outage), the quotes stay as links.
		setTimeout(() => {
			if (!host.querySelector('iframe')) embedsFailed = true;
		}, 8000);
	}

	$effect(() => {
		// Re-run on theme changes too: the posts are re-created in the new theme.
		void mode.current;
		if (pins.length && embedHost && !embedsFailed) loadWidgets(embedHost);
	});

	function short(n: number): string {
		return n >= 1000 ? `${(n / 1000).toFixed(n >= 10000 ? 0 : 1)}k` : String(n);
	}
</script>

<section class="mt-16 flex flex-col items-center gap-4 text-center" data-reveal>
	<p class="type-eyebrow">{t('news.eyebrow')}</p>
	<h2 class="type-title m-0">{t('news.title')}</h2>
	<p class="f5-lead m-0 max-w-[56ch] !text-[18px]">{t('news.intro')}</p>
</section>

{#if feed === null}
	<div class="mx-auto mt-2 grid w-full max-w-[1000px] grid-cols-1 gap-6 md:grid-cols-2" aria-busy="true">
		{#each [0, 1] as i (i)}<div class="f5-widget f5-skeleton h-40"></div>{/each}
	</div>
{:else if native}
	<div class="mx-auto mt-2 grid w-full max-w-[1000px] grid-cols-1 gap-6 md:grid-cols-2" data-reveal>
		{#each feed.posts.slice(0, 6) as p (p.id)}
			<a href={p.url} target="_blank" rel="noopener noreferrer" class="f5-widget f5-widget--flush text-left">
				<span class="flex items-center gap-2.5">
					{#if p.avatarUrl}
						<img src={p.avatarUrl} alt="" width="36" height="36" loading="lazy" referrerpolicy="no-referrer" class="size-9 rounded-full bg-sunken object-cover" />
					{/if}
					<span class="flex min-w-0 flex-col">
						<span class="truncate text-[14px] font-semibold text-text">{p.name}</span>
						<span class="truncate font-ui text-[13px] text-text-3">@{p.handle} · {ago(p.createdAt)}</span>
					</span>
				</span>
				<p class="m-0 whitespace-pre-line break-words text-[14px] text-text-2">{p.text}</p>
				<span class="mt-auto flex gap-4 font-ui text-[13px] text-text-3 [--f5-icon-size:14px]">
					<span class="inline-flex items-center gap-1"><Icon name="chat_bubble" />{short(p.replies)}<span class="sr-only">{t('news.replies')}</span></span>
					<span class="inline-flex items-center gap-1"><Icon name="repeat" />{short(p.reposts)}<span class="sr-only">{t('news.reposts')}</span></span>
					<span class="inline-flex items-center gap-1"><Icon name="favorite" />{short(p.likes)}<span class="sr-only">{t('news.likes')}</span></span>
				</span>
			</a>
		{/each}
	</div>
{:else if pins.length}
	<div bind:this={embedHost} class="news-pins mx-auto mt-2 w-full max-w-[1000px] columns-1 gap-6 md:columns-2" data-reveal>
		{#each pins as p (p.id)}
			<div class="mb-6 break-inside-avoid">
				{#key mode.current}
					<blockquote class="twitter-tweet f5-widget f5-widget--flush m-0 text-left" data-theme={mode.current === 'dark' ? 'dark' : 'light'} data-dnt="true" data-conversation="none">
						<CreatorChip handle={p.handle} />
						<a href={p.url} target="_blank" rel="noopener noreferrer" class="w-fit text-[13px] font-semibold text-signal-hi">
							{t(embedsFailed ? 'news.readOnX' : 'news.loadingPost')}
						</a>
					</blockquote>
				{/key}
			</div>
		{/each}
	</div>
	<p class="mx-auto mt-1 flex flex-wrap justify-center gap-x-4 gap-y-1 text-[13px] text-text-3">
		{#each handles as handle (handle)}
			<a href="https://x.com/{handle}" target="_blank" rel="noopener noreferrer" class="font-semibold text-text-2 hover:text-text">{t('news.follow', { handle })}</a>
		{/each}
	</p>
{:else}
	<div class="mx-auto mt-2 grid w-full max-w-[1000px] grid-cols-1 gap-6 md:grid-cols-2" data-reveal>
		{#each handles as handle (handle)}
			<a href="https://x.com/{handle}" target="_blank" rel="noopener noreferrer" class="f5-widget f5-widget--flush !flex-row items-center justify-between gap-3 !py-4 !pl-4">
				<CreatorChip {handle} />
				<span class="inline-flex items-center gap-1.5 font-semibold text-text-2">{t('news.seePosts')}<Icon name="arrow_forward" size={20} /></span>
			</a>
		{/each}
	</div>
{/if}
