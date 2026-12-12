<script lang="ts">
	// A creator's X profile: their profile picture (loaded through unavatar.io) with the handle, linking to x.com.
	let { handle, small = false }: { handle: string; small?: boolean } = $props();
	let failed = $state(false);
</script>

<a
	href="https://x.com/{handle}"
	target="_blank"
	rel="noopener noreferrer"
	class="inline-flex w-fit items-center rounded-full font-semibold transition-colors duration-150 {small
		? 'gap-1.5 text-[11.5px] text-text-2 hover:text-text'
		: 'h-9 gap-2 border border-line bg-panel py-1 pl-1 pr-3 text-[13px] text-text hover:border-line-strong hover:bg-hover'}"
>
	{#if failed}
		<span class="grid {small ? 'size-[18px] text-[9px]' : 'size-7 font-ui text-[13px]'} place-items-center rounded-full bg-sunken text-text-2" aria-hidden="true">{handle.charAt(0).toUpperCase()}</span>
	{:else}
		<img
			src="https://unavatar.io/x/{handle}?fallback=false"
			alt=""
			width="28"
			height="28"
			loading="lazy"
			referrerpolicy="no-referrer"
			class="{small ? 'size-[18px]' : 'size-7'} rounded-full bg-sunken object-cover"
			onerror={() => (failed = true)}
		/>
	{/if}
	@{handle}
</a>
