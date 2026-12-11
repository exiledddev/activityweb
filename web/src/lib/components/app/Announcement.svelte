<script lang="ts">
	import * as Dialog from '#lib/components/ui/dialog/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import { t } from '#lib/i18n/index.svelte.js';

	const KEY = 'activity:announcement:memorial-nightmare-eclipse';
	const AVATAR = 'https://unavatar.io/x/nathanRdev?fallback=false';

	function seen() {
		try {
			return globalThis.localStorage?.getItem(KEY) === '1';
		} catch {
			return false;
		}
	}

	let open = $state(!seen());
	let avatarOk = $state(true);

	$effect(() => {
		if (open) return;
		try {
			globalThis.localStorage?.setItem(KEY, '1');
		} catch {}
	});
</script>

<Dialog.Root bind:open>
	<Dialog.Content size="sm">
		<Dialog.Header class="flex-row items-center gap-3">
			{#if avatarOk}
				<img src={AVATAR} alt={t('announcement.avatarAlt')} class="size-10 shrink-0 rounded-full border border-line object-cover" onerror={() => (avatarOk = false)} />
			{:else}
				<span aria-hidden="true" class="flex size-10 shrink-0 items-center justify-center rounded-full border border-line bg-panel text-[13px] font-semibold text-text-2">NR</span>
			{/if}
			<Dialog.Description class="m-0 text-[14px] font-medium text-text">{t('announcement.from')}</Dialog.Description>
		</Dialog.Header>
		<div class="flex flex-col gap-3 overflow-auto p-5">
			<Dialog.Title>{t('announcement.title')}</Dialog.Title>
			<p class="m-0 text-[14px] leading-relaxed text-text-2">{t('announcement.body')}</p>
		</div>
		<Dialog.Footer>
			<Button variant="secondary" onclick={() => (open = false)}>{t('common.close')}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
