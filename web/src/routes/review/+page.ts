import { api, type ReviewList } from '#lib/api.js';
import type { PageLoad } from './$types';

export const load: PageLoad = async ({ fetch }) => {
	try {
		return { review: await api<ReviewList>(fetch, '/review'), error: null };
	} catch (e) {
		return { review: null, error: (e as Error).message };
	}
};
