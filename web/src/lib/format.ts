import { i18n, t } from '#lib/i18n/index.svelte.js';

// Intl formatters follow the interface language (i18n.intl); one of each per locale.
const cache = new Map<string, unknown>();
function cached<T>(key: string, make: () => T): T {
	if (!cache.has(key)) cache.set(key, make());
	return cache.get(key) as T;
}
const nf = () => cached(`n:${i18n.intl}`, () => new Intl.NumberFormat(i18n.intl));
const rtf = () => cached(`r:${i18n.intl}`, () => new Intl.RelativeTimeFormat(i18n.intl, { numeric: 'auto' }));

export function num(n: number | null | undefined, digits = 0): string {
	if (n === null || n === undefined || Number.isNaN(n)) return '–';
	return digits ? n.toFixed(digits) : nf().format(Math.round(n));
}

export function fps(n: number | null | undefined): string {
	if (n === null || n === undefined) return t('common.notMeasured');
	return t('common.fps', { value: Number.isInteger(n) ? n : n.toFixed(1) });
}

export function pct(n: number | null | undefined): string {
	if (n === null || n === undefined) return t('common.notMeasured');
	return t('common.percent', { value: Math.round(n) });
}

const units: [Intl.RelativeTimeFormatUnit, number][] = [
	['year', 31536000],
	['month', 2592000],
	['week', 604800],
	['day', 86400],
	['hour', 3600],
	['minute', 60]
];

export function ago(iso: string | null | undefined, now = Date.now()): string {
	if (!iso) return t('common.never');
	const secs = Math.round((new Date(iso).getTime() - now) / 1000);
	for (const [unit, s] of units) {
		if (Math.abs(secs) >= s) return rtf().format(Math.round(secs / s), unit);
	}
	return t('common.justNow');
}

export function date(iso: string | null | undefined, withTime = false): string {
	if (!iso) return '–';
	return new Date(iso).toLocaleString(i18n.intl, {
		day: 'numeric',
		month: 'short',
		year: 'numeric',
		...(withTime ? { hour: '2-digit', minute: '2-digit' } : {})
	});
}

export function vendorLabel(v: string[]): string {
	return v.map((x) => (x === 'nvidia' || x === 'amd' ? t(`format.${x}`) : x)).join(' + ');
}

export function osLabel(os: string): string {
	return os === 'windows' || os === 'linux' ? t(`format.${os}`) : os;
}

export function confidenceLabel(c: string | undefined): string {
	return t(`format.confidence.${c === 'high' || c === 'medium' ? c : 'low'}`);
}

export function basisLabel(b: string | null): string {
	return b === 'measured' || b === 'rated' || b === 'reported' || b === 'estimated' ? t(`format.basis.${b}`) : t('common.notMeasured');
}

export function initials(name: string): string {
	return name.replace(/[^A-Za-z0-9 ]/g, ' ').trim().charAt(0).toUpperCase() || '?';
}

/** Candidate icon URLs for a build, best first: its own repository icon, then the repo owner's GitHub avatar. */
export function buildIcons(b: { avatarUrl?: string | null; repoUrl?: string | null }): string[] {
	const out: string[] = [];
	if (b.avatarUrl && /^(https?:|\.\/|\/)/.test(b.avatarUrl)) out.push(b.avatarUrl);
	const gh = b.repoUrl?.match(/^https:\/\/github\.com\/([^/]+)/);
	if (gh) {
		const owner = `https://avatars.githubusercontent.com/${gh[1]}?s=96`;
		if (!out.includes(owner)) out.push(owner);
	}
	return out;
}

export interface BuildLink {
	label: string;
	href: string;
	kind: 'download' | 'source' | 'community';
}

/** A source archive (a .zip on a file host, gofile): a download of the code, not a repository page. */
export function isArchive(url: string): boolean {
	try {
		const u = new URL(url);
		return u.hostname === 'gofile.io' || u.hostname.endsWith('fluxerusercontent.com') || /\.(zip|7z|rar|tar\.gz|tgz)$/i.test(u.pathname);
	} catch {
		return false;
	}
}

/** Lines the console (Series S) renders; renderRes is compared with it. */
const CONSOLE_LINES = 720;

/** The render-size note for builds that do not render the console's size (renderRes): below it a penalty, above it a plus. */
export function renderNote(renderRes: string | null | undefined): { text: string; tone: 'bad' | 'good' } | null {
	if (!renderRes) return null;
	return parseInt(renderRes, 10) > CONSOLE_LINES
		? { text: t('format.renderBonus', { res: renderRes }), tone: 'good' }
		: { text: t('format.renderPenalty', { res: renderRes }), tone: 'bad' };
}

/** Outbound links for a build, from real data only. Hosts with a releases page get Download + Source. */
export function buildLinks(b: {
	repoUrl?: string | null;
	releasesUrl?: string | null;
	repo?: { kind: string; host: string; webUrl: string } | null;
}): BuildLink[] {
	const links: BuildLink[] = [];
	const repo = b.repo;
	if (repo && ['github', 'gitea', 'gitlab'].includes(repo.kind)) {
		const releases = repo.kind === 'gitlab' ? '/-/releases' : '/releases';
		links.push({ label: t('format.link.download'), href: b.releasesUrl ?? `${repo.webUrl.replace(/\/+$/, '')}${releases}`, kind: 'download' });
		links.push({ label: t(repo.kind === 'github' ? 'format.link.github' : 'format.link.source'), href: repo.webUrl, kind: 'source' });
	} else if (b.repoUrl) {
		const host = repo?.host ?? new URL(b.repoUrl).host;
		const community: Record<string, string> = { 'discord.gg': 'discord', 'discord.com': 'discord', 'fluxer.gg': 'fluxer' };
		if (community[host]) links.push({ label: t(`format.link.${community[host]}`), href: b.repoUrl, kind: 'community' });
		else if (isArchive(b.repoUrl)) links.push({ label: t('format.link.source'), href: b.repoUrl, kind: 'source' });
		else links.push({ label: t('format.link.download'), href: b.repoUrl, kind: 'download' });
	}
	return links;
}

// Key figures in prose (ranks, percentages, FPS, frame times, hardware, resolutions) get emphasis.
const METRIC = new RegExp(
	[
		String.raw`#\d+(?:\s+overall)?`,
		String.raw`\d+(?:\.\d+)?\s*(?:Avg|Median|Min|Max|average|median|min)\s*FPS`,
		String.raw`\d+(?:\.\d+)?\s*FPS`,
		String.raw`\d+(?:\.\d+)?\s+(?:Avg|Median|Min|Max)\b`,
		String.raw`\d+(?:\.\d+)?\s*ms(?:\s+(?:median|p95|p99|avg))?`,
		String.raw`\d+(?:\.\d+)?\s*%(?:\s+(?:overall|stability|graphics|performance|story))?`,
		String.raw`\d{1,3}(?:,\d{3})+\s+(?:gameplay\s+)?frames`,
		String.raw`\d+\s*×\s*\d+`,
		String.raw`(?:NVIDIA\s+)?(?:GeForce\s+)?RTX\s*\d{4}(?:\s*Ti)?(?:\s+\d+\s*GB)?`,
		String.raw`(?:AMD\s+)?(?:Radeon\s+)?RX\s*\d{4}(?:\s*XT)?(?:\s+\d+\s*GB)?`,
		String.raw`(?:AMD\s+)?Ryzen\s+\d\s+\w+`,
		String.raw`\d+\s*GB(?:\s+(?:of\s+)?(?:V?RAM))?`,
		String.raw`\bv\d+(?:\.\d+){1,3}\b`
	].join('|'),
	'g'
);

export function metricParts(text: string | null | undefined): { text: string; metric: boolean }[] {
	if (!text) return [];
	const out: { text: string; metric: boolean }[] = [];
	let last = 0;
	for (const m of text.matchAll(METRIC)) {
		if (m.index! > last) out.push({ text: text.slice(last, m.index), metric: false });
		out.push({ text: m[0], metric: true });
		last = m.index! + m[0].length;
	}
	if (last < text.length) out.push({ text: text.slice(last), metric: false });
	return out;
}

/** Solid progress colour: red when low, through amber and yellow, to green when nearly complete. */
export function progressColor(value: number | null | undefined): string {
	const v = Math.max(0, Math.min(100, value ?? 0));
	const hue = 25 + (v / 100) * 120;
	return `oklch(0.72 0.17 ${hue.toFixed(1)})`;
}

/** Stored import texts (snapshot reasons, retirement notes) name the old site and its commits.
 *  Show them as "old bench reports" instead; the rows themselves stay as recorded. */
export function oldReportsText(s: string | null | undefined): string {
	if (!s) return '';
	return s
		.replace(/Imported from actiVIty v1 (?:at )?commit \w+\./g, t('format.oldReports.imported'))
		.replace(/Removed from actiVIty v1 after commit \S+\./g, t('format.oldReports.removed'))
		.replace(/Last actiVIty v1 record before removal\./g, t('format.oldReports.lastRecord'))
		.replace(/actiVIty v1/g, t('format.oldReports.name'));
}
