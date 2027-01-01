<script lang="ts" module>
	import { cn, type WithElementRef } from '#lib/utils.js';
	import type { HTMLAnchorAttributes, HTMLButtonAttributes } from 'svelte/elements';
	import { type VariantProps, tv } from 'tailwind-variants';

	// shadcn-svelte Button API on Framework5's .f5-btn: a pill, and with `icon` a
	// separate icon circle the pill is carved around (concentric empty ring).
	// default = the view's one accent action (.f5-btn--primary).
	export const buttonVariants = tv({
		base: 'f5-btn shrink-0 whitespace-nowrap aria-busy:cursor-progress',
		variants: {
			variant: {
				default: 'f5-btn--primary',
				secondary: '',
				outline: '',
				ghost: 'f5-btn--ghost',
				destructive: 'f5-btn--danger',
				link: 'f5-btn--ghost !h-auto !px-0 text-signal-hi hover:!bg-transparent hover:underline',
				hero: 'f5-btn--primary',
				'hero-secondary': ''
			},
			size: {
				sm: 'f5-btn--sm',
				default: '',
				lg: 'f5-btn--lg',
				icon: 'f5-btn--icon',
				'icon-sm': 'f5-btn--icon f5-btn--sm'
			}
		},
		defaultVariants: { variant: 'default', size: 'default' }
	});

	export type ButtonVariant = VariantProps<typeof buttonVariants>['variant'];
	export type ButtonSize = VariantProps<typeof buttonVariants>['size'];

	export type ButtonProps = WithElementRef<HTMLButtonAttributes> &
		WithElementRef<HTMLAnchorAttributes> & {
			variant?: ButtonVariant;
			size?: ButtonSize;
			/** Material Symbols name for the icon circle. */
			icon?: string;
			/** Put the icon circle at the end (forward actions). */
			iconEnd?: boolean;
		};
</script>

<script lang="ts">
	let {
		class: className,
		variant = 'default',
		size = 'default',
		icon,
		iconEnd = false,
		ref = $bindable(null),
		href = undefined,
		type = 'button',
		disabled,
		children,
		...restProps
	}: ButtonProps = $props();

	const iconOnly = $derived(size === 'icon' || size === 'icon-sm');
	const cls = $derived(cn(buttonVariants({ variant, size }), iconEnd && 'f5-btn--icon-end', className));
</script>

{#snippet inner()}
	{#if iconOnly}
		<span class="f5-btn__icon">{#if icon}<span class="f5-icon" aria-hidden="true">{icon}</span>{:else}{@render children?.()}{/if}</span>
	{:else}
		{#if icon}<span class="f5-btn__icon"><span class="f5-icon" aria-hidden="true">{icon}</span></span>{/if}
		<span class="f5-btn__label">{@render children?.()}</span>
	{/if}
{/snippet}

{#if href}
	<a
		bind:this={ref}
		data-slot="button"
		class={cls}
		href={disabled ? undefined : href}
		aria-disabled={disabled}
		role={disabled ? 'link' : undefined}
		tabindex={disabled ? -1 : undefined}
		{...restProps}
	>
		{@render inner()}
	</a>
{:else}
	<button bind:this={ref} data-slot="button" class={cls} {type} {disabled} {...restProps}>
		{@render inner()}
	</button>
{/if}
