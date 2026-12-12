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
		<Dialog.Header class="!flex-row items-center !gap-3 !pl-2 !pt-2">
			{#if avatarOk}
				<img src={AVATAR} alt={t('announcement.avatarAlt')} class="size-12 shrink-0 rounded-full object-cover [mask:var(--f5-round-mask)]" onerror={() => (avatarOk = false)} />
			{:else}
				<span aria-hidden="true" class="flex size-12 shrink-0 items-center justify-center rounded-full bg-[var(--f5-surface-3)] text-[15px] font-bold text-text [mask:var(--f5-round-mask)]">NR</span>
			{/if}
			<Dialog.Description class="!m-0 text-[16px] font-semibold !text-text">{t('announcement.from')}</Dialog.Description>
		</Dialog.Header>
		<Dialog.Body>
			<Dialog.Title>{t('announcement.title')}</Dialog.Title>
			<p class="m-0 text-[16px] leading-relaxed text-text-2">{t('announcement.body')}</p>
		</Dialog.Body>
		<Dialog.Footer>
			<Button variant="secondary" icon="close" onclick={() => (open = false)}>{t('common.close')}</Button>
		</Dialog.Footer>
	</Dialog.Content>
</Dialog.Root>
