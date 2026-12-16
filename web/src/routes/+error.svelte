<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import { t } from '#lib/i18n/index.svelte.js';

	// Typographic error page: the status code set huge in Urbanist, its middle digit in the
	// page accent (like the 5 in the F5 mark), then eyebrow, title, line and the way out.
	const status = $derived(page.status || 500);
	const digits = $derived(String(status).split(''));
	const notFound = $derived(status === 404);
</script>

<section class="site-container error-page" aria-labelledby="error-title">
	<p class="error-page__code" aria-hidden="true">
		{#each digits as d, i}<span class={i === 1 ? 'error-page__mid' : ''}>{d}</span>{/each}
	</p>
	<p class="f5-eyebrow">{t('error.eyebrow', { status })}</p>
	<h1 id="error-title" class="error-page__title">{t(notFound ? 'error.notFound' : 'error.couldNotLoad')}</h1>
	<p class="error-page__body">{notFound ? t('error.notFoundBody') : (page.error?.message ?? t('error.body'))}</p>
	<div class="error-page__actions">
		<Button href="/" icon="home">{t('error.goHome')}</Button>
		<Button href="/builds" variant="ghost" icon="format_list_numbered">{t('error.seeBuilds')}</Button>
	</div>
</section>
