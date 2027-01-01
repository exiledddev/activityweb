<script lang="ts">
	import { Toaster as Sonner, type ToasterProps } from 'svelte-sonner';
	const mode = { current: 'dark' as const }; // Framework5 is dark only

	let { ...restProps }: ToasterProps = $props();
</script>

<!-- NCF notices: bottom right, inverted, no rich colours, 200 ms in / 300 ms out. -->
<Sonner
	theme={mode.current}
	position="bottom-right"
	offset={20}
	gap={8}
	toastOptions={{
		unstyled: true,
		classes: {
			toast: 'flex w-[356px] items-center gap-2.5 rounded-md bg-toast-bg py-2 pl-3.5 pr-2 text-[13px] font-medium text-toast-text shadow-ncf-float',
			title: 'font-semibold',
			description: 'opacity-80',
			actionButton: 'ml-auto rounded-sm px-2.5 py-1.5 text-inherit opacity-80 hover:opacity-100',
			icon: 'text-toast-ok'
		}
	}}
	{...restProps}
/>
