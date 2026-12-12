// `key` is an i18n key (locales/en.json); read it with t() where it renders.
export const home = { href: '/', key: 'nav.overview', icon: 'home' };

/** Top navigation, in reading order. */
export const nav = [
	{ href: '/builds', key: 'nav.builds', icon: 'format_list_numbered' },
	{ href: '/review', key: 'nav.review', icon: 'hourglass_top' },
	{ href: '/activity', key: 'nav.activity', icon: 'timeline' },
	{ href: '/compare', key: 'nav.compare', icon: 'view_column_2' },
	{ href: '/estimate', key: 'nav.estimate', icon: 'speed' },
	{ href: '/method', key: 'nav.method', icon: 'balance' }
];

export const allPages = [home, ...nav.map((n) => (n.href === '/method' ? { ...n, key: 'nav.howScoringWorks' } : n))];

export function isActive(path: string, href: string) {
	return href === '/' ? path === '/' : path === href || path.startsWith(href + '/');
}
