<script lang="ts">
	import { onMount } from 'svelte';
	import { api } from '#lib/api.js';
	import LogoMark from './LogoMark.svelte';
	import { t } from '#lib/i18n/index.svelte.js';
	import Rich from '#lib/i18n/Rich.svelte';

	interface DiscordInfo {
		inviteUrl: string;
		name: string | null;
		iconUrl: string | null;
		members: number | null;
		online: number | null;
	}

	let info = $state<DiscordInfo>({ inviteUrl: 'https://discord.gg/V3PH3NQwAy', name: null, iconUrl: null, members: null, online: null });
	let iconFailed = $state(false);

	onMount(() => {
		api<DiscordInfo>(fetch, '/discord')
			.then((d) => (info = { ...info, ...d, inviteUrl: d.inviteUrl || info.inviteUrl }))
			.catch(() => {});
	});
</script>

<!-- Discord invite: a flush widget row; the server icon in a round backing, a neutral carved button. -->
<a href={info.inviteUrl} target="_blank" rel="noopener noreferrer" class="f5-widget group !flex-row flex-wrap items-start gap-x-4 gap-y-3 !p-2 phone:flex-nowrap phone:items-center" data-reveal>
	<span class="grid size-12 shrink-0 place-items-center overflow-hidden rounded-full bg-[var(--f5-surface-3)] [mask:var(--f5-round-mask)]">
		{#if info.iconUrl && !iconFailed}
			<img src={info.iconUrl} alt="" width="48" height="48" class="size-full object-cover" onerror={() => (iconFailed = true)} />
		{:else}
			<LogoMark class="!h-[14px]" />
		{/if}
	</span>
	<span class="flex min-w-0 flex-1 basis-[calc(100%-64px)] flex-col gap-0.5 py-1 phone:basis-auto">
		<span class="text-[17px] font-bold leading-tight text-text">{t('discord.title', { name: info.name ?? 'actiVIty' })}</span>
		<span class="font-ui text-[13px] leading-snug text-text-2">
			{t('discord.body')}
			{#if info.members}<Rich k={info.online ? 'discord.membersOnline' : 'discord.members'} params={{ members: info.members, online: info.online ?? 0 }} />{/if}
		</span>
	</span>
	<span class="f5-btn ml-16 phone:ml-0">
		<span class="f5-btn__icon"><svg viewBox="0 0 24 24" class="size-[22px]" fill="currentColor" aria-hidden="true"><path d="M20.317 4.3698a19.7913 19.7913 0 00-4.8851-1.5152.0741.0741 0 00-.0785.0371c-.211.3753-.4447.8648-.6083 1.2495-1.8447-.2762-3.68-.2762-5.4868 0-.1636-.3933-.4058-.8742-.6177-1.2495a.077.077 0 00-.0785-.037 19.7363 19.7363 0 00-4.8852 1.515.0699.0699 0 00-.0321.0277C.5334 9.0458-.319 13.5799.0992 18.0578a.0824.0824 0 00.0312.0561c2.0528 1.5076 4.0413 2.4228 5.9929 3.0294a.0777.0777 0 00.0842-.0276c.4616-.6304.8731-1.2952 1.226-1.9942a.076.076 0 00-.0416-.1057c-.6528-.2476-1.2743-.5495-1.8722-.8923a.077.077 0 01-.0076-.1277c.1258-.0943.2517-.1923.3718-.2914a.0743.0743 0 01.0776-.0105c3.9278 1.7933 8.18 1.7933 12.0614 0a.0739.0739 0 01.0785.0095c.1202.099.246.1981.3728.2924a.077.077 0 01-.0066.1276 12.2986 12.2986 0 01-1.873.8914.0766.0766 0 00-.0407.1067c.3604.698.7719 1.3628 1.225 1.9932a.076.076 0 00.0842.0286c1.961-.6067 3.9495-1.5219 6.0023-3.0294a.077.077 0 00.0313-.0552c.5004-5.177-.8382-9.6739-3.5485-13.6604a.061.061 0 00-.0312-.0286zM8.02 15.3312c-1.1825 0-2.1569-1.0857-2.1569-2.419 0-1.3332.9555-2.4189 2.157-2.4189 1.2108 0 2.1757 1.0952 2.1568 2.419 0 1.3332-.9555 2.4189-2.1569 2.4189zm7.9748 0c-1.1825 0-2.1569-1.0857-2.1569-2.419 0-1.3332.9554-2.4189 2.1569-2.4189 1.2108 0 2.1757 1.0952 2.1568 2.419 0 1.3332-.946 2.4189-2.1568 2.4189Z" /></svg></span>
		<span class="f5-btn__label">{t('discord.join')}</span>
	</span>
</a>
