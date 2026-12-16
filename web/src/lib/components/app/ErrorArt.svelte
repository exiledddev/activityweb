<script lang="ts">
	// Line drawing for the error page (routes/+error.svelte): a monitor showing the status code
	// in the page accent, with its cable unplugged. Colours are F5 tokens only (classes in site.css).
	let { code = '404' }: { code?: string } = $props();
</script>

<svg class="error-art" viewBox="0 0 480 372" role="img" aria-hidden="true">
	<!-- floating marks -->
	<circle class="error-art__mark" cx="22" cy="60" r="7" />
	<path class="error-art__mark" d="M462 24v16M454 32h16" />
	<circle class="error-art__mark" cx="458" cy="196" r="4" />

	<!-- monitor: shell r30, screen inset 16 so r14 (concentric) -->
	<rect class="error-art__shell" x="40" y="16" width="400" height="256" rx="30" />
	<rect class="error-art__screen" x="56" y="32" width="368" height="212" rx="14" />
	<circle class="error-art__led" cx="240" cy="258" r="3.5" />

	<!-- screen content -->
	<text class="error-art__code" x="240" y="140" text-anchor="middle" dominant-baseline="central">{code}</text>
	<rect class="error-art__line" x="170" y="196" width="88" height="8" rx="4" />
	<rect class="error-art__line" x="266" y="196" width="28" height="8" rx="4" />
	<rect class="error-art__cursor" x="302" y="192" width="8" height="16" rx="3" />

	<!-- stand -->
	<path class="error-art__stroke" d="M212 272 202 322M268 272 278 322" />
	<rect class="error-art__shell" x="150" y="322" width="180" height="16" rx="8" />

	<!-- cable, unplugged -->
	<path class="error-art__stroke" d="M318 334c28 0 30 22 58 22h22" />
	<g class="error-art__plug">
		<rect class="error-art__shell" x="398" y="346" width="26" height="20" rx="6" />
		<path class="error-art__stroke" d="M424 351h10M424 361h10" />
	</g>
	<path class="error-art__spark" d="M448 340l6-6M452 356h9M448 372l6 6" />
</svg>
