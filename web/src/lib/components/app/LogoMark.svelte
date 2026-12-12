<script lang="ts">
	// AV monogram: a crossbar-less Λ and a V built from bold slanted strokes and upright stems.
	// Framework5 brand logic (like its F5 mark): the first glyph in text white, the second in the accent.
	let { class: className = '' }: { class?: string } = $props();
</script>

<svg viewBox="0 0 120 50" class="h-[18px] w-auto shrink-0 {className}" aria-hidden="true" focusable="false">
	<!-- Λ: a slanted stroke leaning into an upright stem, flat ends -->
	<path fill="var(--f5-text)" d="M0 50 L44 0 L56 0 L56 50 L44 50 L44 18.2 L16 50 Z" />
	<!-- V: an upright stem kicking out into a slanted stroke -->
	<path fill="var(--f5-accent)" d="M64 0 L76 0 L76 31.8 L104 0 L120 0 L76 50 L64 50 Z" />
</svg>
