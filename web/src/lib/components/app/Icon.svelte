<script lang="ts">
	import type { HTMLAttributes } from 'svelte/elements';
	import { cn } from '#lib/utils.js';

	// Framework5 icon: a Material Symbols Rounded glyph (filled, rounded), sized by
	// --f5-icon-size (inherited, so a parent can size every icon inside it) or `size`.
	let { name, size, class: className, ...rest }: HTMLAttributes<HTMLSpanElement> & { name: string; size?: number } = $props();
</script>

<span class={cn('f5-icon', className)} style:--f5-icon-size={size ? `${size}px` : undefined} aria-hidden="true" {...rest}>{name}</span>
