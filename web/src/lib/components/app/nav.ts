import HomeIcon from '@lucide/svelte/icons/house';
import ListIcon from '@lucide/svelte/icons/list-ordered';
import ActivityIcon from '@lucide/svelte/icons/activity';
import ColumnsIcon from '@lucide/svelte/icons/columns-2';
import GaugeIcon from '@lucide/svelte/icons/gauge';
import ScaleIcon from '@lucide/svelte/icons/scale';
import HourglassIcon from '@lucide/svelte/icons/hourglass';

// `key` is an i18n key (locales/en.json); read it with t() where it renders.
export const home = { href: '/', key: 'nav.overview', icon: HomeIcon };

/** Top navigation, in reading order. */
export const nav = [
	{ href: '/builds', key: 'nav.builds', icon: ListIcon },
	{ href: '/review', key: 'nav.review', icon: HourglassIcon },
	{ href: '/activity', key: 'nav.activity', icon: ActivityIcon },
	{ href: '/compare', key: 'nav.compare', icon: ColumnsIcon },
	{ href: '/estimate', key: 'nav.estimate', icon: GaugeIcon },
	{ href: '/method', key: 'nav.method', icon: ScaleIcon }
];

export const allPages = [home, ...nav.map((n) => (n.href === '/method' ? { ...n, key: 'nav.howScoringWorks' } : n))];

export function isActive(path: string, href: string) {
	return href === '/' ? path === '/' : path === href || path.startsWith(href + '/');
}
