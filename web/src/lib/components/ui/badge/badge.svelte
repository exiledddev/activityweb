<script lang="ts" module>
	import { type VariantProps, tv } from 'tailwind-variants';

	// Framework5 chips (links, filters, facts) and badges (status, counts). Coloured ones are opaque mixes.
	export const badgeVariants = tv({
		base: 'shrink-0 whitespace-nowrap [--f5-icon-size:16px]',
		variants: {
			variant: {
				chip: 'f5-chip',
				info: 'f5-chip',
				tag: 'f5-badge',
				'tag-1': 'f5-badge f5-badge--success',
				'tag-2': 'f5-badge !bg-tag-soft-3 !text-tag-text-3',
				'tag-3': 'f5-badge !bg-tag-soft-3 !text-tag-text-3',
				'tag-danger': 'f5-badge f5-badge--danger'
			}
		},
		defaultVariants: { variant: 'tag' }
	});
	export type BadgeVariant = VariantProps<typeof badgeVariants>['variant'];
</script>

<script lang="ts">
	import type { HTMLAnchorAttributes } from 'svelte/elements';
	import { cn, type WithElementRef } from '#lib/utils.js';

	let {
		ref = $bindable(null),
		href,
		class: className,
		variant = 'tag',
		children,
		...restProps
	}: WithElementRef<HTMLAnchorAttributes> & { variant?: BadgeVariant } = $props();
</script>

<svelte:element
	this={href ? 'a' : 'span'}
	bind:this={ref}
	data-slot="badge"
	{href}
	class={cn(badgeVariants({ variant }), className)}
	{...restProps}
>
	{@render children?.()}
</svelte:element>
