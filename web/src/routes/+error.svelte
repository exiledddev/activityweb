<script lang="ts">
	import Icon from '#lib/components/app/Icon.svelte';
	import { page } from '$app/state';
	import { Button } from '#lib/components/ui/button/index.js';
	import EmptyState from '#lib/components/app/EmptyState.svelte';
	import { t } from '#lib/i18n/index.svelte.js';
</script>

<div class="site-container flex min-h-[50vh] items-center justify-center py-16">
	<EmptyState
		tone={page.status === 404 ? 'empty' : 'critical'}
		title={t(page.status === 404 ? 'error.notFound' : 'error.couldNotLoad')}
		body={page.error?.message ?? t('error.body')}
	>
		{#snippet icon()}<Icon name="explore" />{/snippet}
		{#snippet action()}<Button href="/" icon="home">{t('error.goHome')}</Button>{/snippet}
	</EmptyState>
</div>
