<script lang="ts">
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import { t } from '#lib/i18n/index.svelte.js';

	// Error page: a widget drawn as a monitor (rounded shell, inset screen) with the status code
	// on its screen in the page accent, then eyebrow, title, one line and the ways out.
	const status = $derived(page.status || 500);
	const notFound = $derived(status === 404);
</script>

<section class="site-container error-page" aria-labelledby="error-title">
	<div class="f5-widget error-screen" aria-hidden="true">
		<div class="f5-widget__body error-screen__body">{status}</div>
	</div>
	<p class="f5-eyebrow">{t('error.eyebrow', { status })}</p>
	<h1 id="error-title" class="error-page__title">{t(notFound ? 'error.notFound' : 'error.couldNotLoad')}</h1>
	<p class="error-page__body">{notFound ? t('error.notFoundBody') : (page.error?.message ?? t('error.body'))}</p>
	<div class="error-page__actions">
		<Button href="/" icon="home">{t('error.goHome')}</Button>
		<Button href="/builds" variant="ghost" icon="format_list_numbered">{t('error.seeBuilds')}</Button>
	</div>
</section>
