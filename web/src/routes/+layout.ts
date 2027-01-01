import { api, type Overview } from '#lib/api.js';
import { i18n } from '#lib/i18n/index.svelte.js';
import type { LayoutLoad } from './$types';

export * from '#lib/page-options.js';

export const load: LayoutLoad = async ({ fetch, depends }) => {
	depends('app:overview');
	await i18n.init();
	try {
		return { overview: await api<Overview>(fetch, '/overview'), overviewError: null };
	} catch (e) {
		return { overview: null, overviewError: (e as Error).message };
	}
};
