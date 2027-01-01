<script lang="ts">
	import { mergeProps } from 'bits-ui';
	import * as DropdownMenu from '#lib/components/ui/dropdown-menu/index.js';
	import { Button } from '#lib/components/ui/button/index.js';
	import IconTip from './IconTip.svelte';
	import { t } from '#lib/i18n/index.svelte.js';
	import { accent, ACCENTS } from '#lib/accent.svelte.js';

	// Top-bar accent colour menu, next to the language one. Saved in this browser; pink when unset.
	const current = $derived(t(`accent.name.${accent.value}`));
</script>

<DropdownMenu.Root>
	<DropdownMenu.Trigger>
		{#snippet child({ props: menuProps })}
			<IconTip text={t('accent.current', { name: current })}>
				{#snippet children(tipProps)}
					<Button {...mergeProps(menuProps, tipProps)} variant="ghost" size="icon" aria-label={t('accent.change')} icon="palette">
					</Button>
				{/snippet}
			</IconTip>
		{/snippet}
	</DropdownMenu.Trigger>
	<DropdownMenu.Content align="end" class="min-w-[200px]">
		<DropdownMenu.RadioGroup class="flex flex-col gap-0.5" value={accent.value} onValueChange={(v) => accent.set(v)} aria-label={t('accent.label')}>
			{#each ACCENTS as a (a)}
				<DropdownMenu.RadioItem value={a}>
					<span class="flex items-center gap-2.5">
						<span class="accent-swatch" style:--swatch="var(--site-swatch-{a})" aria-hidden="true"></span>
						{t(`accent.name.${a}`)}
					</span>
				</DropdownMenu.RadioItem>
			{/each}
		</DropdownMenu.RadioGroup>
	</DropdownMenu.Content>
</DropdownMenu.Root>
