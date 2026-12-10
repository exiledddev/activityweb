<script lang="ts">
	import { mergeProps } from 'bits-ui';
	import LanguagesIcon from '@lucide/svelte/icons/languages';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import IconTip from './IconTip.svelte';
	import { i18n, t, available, type Locale } from '#lib/i18n/index.svelte.js';

	// Top-bar language menu. Lists only locales that have a message file; names are in their own language.
	const current = $derived(available.find((l) => l.code === i18n.locale)?.name ?? 'English');
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props: menuProps })}
			<IconTip text={t('language.current', { name: current })}>
				{#snippet children(tipProps)}
					<Button {...mergeProps(menuProps, tipProps)} variant="ghost" size="icon" class="size-9 phone:size-[42px]" aria-label={t('language.change')}>
						<LanguagesIcon strokeWidth={1.8} />
					</Button>
				{/snippet}
			</IconTip>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="max-h-[min(480px,calc(100dvh-96px))] min-w-[200px] overflow-y-auto">
		<DropdownMenu.RadioGroup value={i18n.locale} onValueChange={(v) => i18n.set(v as Locale)} aria-label={t('language.label')}>
			{#each available as l (l.code)}
				<DropdownMenu.RadioItem value={l.code} lang={l.code}>{l.name}</DropdownMenu.RadioItem>
			{/each}
		</DropdownMenu.RadioGroup>
	</DropdownMenu.Content>
</DropdownMenu.Root>
