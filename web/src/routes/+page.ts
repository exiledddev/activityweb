import { api, type ReviewList } from '#lib/api.js';
import type { PageLoad } from './$types';

// The overview comes from the layout; the page adds the under-review list. A failure only hides that card.
export const load: PageLoad = async ({ fetch }) => {
	try {
		return { review: await api<ReviewList>(fetch, '/review') };
	} catch {
		return { review: null };
	}
};
