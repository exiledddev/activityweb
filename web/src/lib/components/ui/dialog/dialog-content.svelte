<script lang="ts">
	import { t } from '#lib/i18n/index.svelte.js';
	import { Dialog as DialogPrimitive } from 'bits-ui';
	import type { Snippet } from 'svelte';
	import { cn } from '#lib/utils.js';
	import Overlay from './dialog-overlay.svelte';

	// Framework5 modal: solid shell (radius 32, gap 8) with a darker inset body;
	// the close button is a 48px ghost circle at the shell gap, so it is concentric.
	let {
		ref = $bindable(null),
		class: className,
		size = 'default',
		showClose = true,
		children,
		...restProps
	}: DialogPrimitive.ContentProps & { size?: 'default' | 'sm' | 'wide'; showClose?: boolean; children?: Snippet } = $props();

	const widths = { sm: 'w-[min(460px,calc(100vw-32px))]', default: 'w-[min(680px,calc(100vw-32px))]', wide: 'w-[min(1040px,calc(100vw-32px))]' };
</script>

<DialogPrimitive.Portal>
	<Overlay />
	<DialogPrimitive.Content
		bind:ref
		data-slot="dialog-content"
		class={cn(
			'f5-modal z-50 !flex flex-col outline-none data-[state=open]:animate-in data-[state=open]:fade-in-0 data-[state=open]:zoom-in-[0.97] data-[state=open]:duration-200 data-[state=closed]:animate-out data-[state=closed]:fade-out-0 data-[state=closed]:duration-150',
			widths[size],
			className
		)}
		{...restProps}
	>
		{@render children?.()}
		{#if showClose}
			<DialogPrimitive.Close class="f5-btn f5-btn--ghost f5-btn--icon !absolute right-2 top-2" aria-label={t('common.close')}>
				<span class="f5-btn__icon"><span class="f5-icon" aria-hidden="true">close</span></span>
			</DialogPrimitive.Close>
		{/if}
	</DialogPrimitive.Content>
</DialogPrimitive.Portal>
