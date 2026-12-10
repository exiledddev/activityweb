<script lang="ts" module>
	import { cn, type WithElementRef } from '#lib/utils.js';
	import type { HTMLAnchorAttributes, HTMLButtonAttributes } from 'svelte/elements';
	import { type VariantProps, tv } from 'tailwind-variants';

	// shadcn-svelte Button, restyled to ncf-mesh (knowledge/16-shadcn-svelte-mapping.md).
	export const buttonVariants = tv({
		base: 'inline-flex shrink-0 items-center justify-center gap-2 whitespace-nowrap rounded-full border border-transparent font-semibold leading-none transition-[background-color,border-color,color,box-shadow,transform] duration-150 ease-ncf-out active:translate-y-px disabled:pointer-events-none disabled:opacity-45 disabled:active:translate-y-0 aria-disabled:pointer-events-none aria-disabled:opacity-45 aria-busy:cursor-progress focus-visible:outline-2 focus-visible:outline-offset-2 focus-visible:outline-focus [&_svg]:pointer-events-none [&_svg]:shrink-0 [&_svg]:fill-none',
		variants: {
			variant: {
				default: 'bg-signal text-ink hover:bg-signal-deep',
				secondary: 'bg-panel text-text hover:bg-[var(--panel-hover)]',
				outline: 'bg-panel-2 border-line-strong text-text hover:bg-hover',
				ghost: 'text-text-2 hover:bg-hover hover:text-text',
				destructive: 'bg-danger text-on-danger hover:brightness-90',
				link: 'h-auto px-0 text-signal-hi underline-offset-4 hover:underline',
				hero: 'hero-primary hover:opacity-90',
				'hero-secondary': 'hero-secondary hover:bg-white/20'
			},
			size: {
				sm: 'h-9 px-4 text-[13px] [&_svg]:size-4',
				default: 'h-[42px] px-5 text-[14px] [&_svg]:size-[18px]',
				lg: 'h-[52px] px-[26px] text-[15.5px] [&_svg]:size-[18px]',
				icon: 'size-[42px] p-0 text-text-2 hover:text-text [&_svg]:size-[18px]',
				'icon-sm': 'size-8 p-0 text-text-2 hover:text-text [&_svg]:size-4'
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
		};
</script>

<script lang="ts">
	let {
		class: className,
		variant = 'default',
		size = 'default',
		ref = $bindable(null),
		href = undefined,
		type = 'button',
		disabled,
		children,
		...restProps
	}: ButtonProps = $props();
</script>

{#if href}
	<a
		bind:this={ref}
		data-slot="button"
		class={cn(buttonVariants({ variant, size }), className)}
		href={disabled ? undefined : href}
		aria-disabled={disabled}
		role={disabled ? 'link' : undefined}
		tabindex={disabled ? -1 : undefined}
		{...restProps}
	>
		{@render children?.()}
	</a>
{:else}
	<button
		bind:this={ref}
		data-slot="button"
		class={cn(buttonVariants({ variant, size }), className)}
		{type}
		{disabled}
		{...restProps}
	>
		{@render children?.()}
	</button>
{/if}
