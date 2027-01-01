// Interface language. English (locales/en.json) is bundled and is the fallback for any missing key;
// every other locales/<code>.json is loaded on demand. A locale shows up in the switcher only once its
// file exists. See docs/frontend/i18n.md.
import en from './locales/en.json';

export type Messages = { [key: string]: string | Messages };
type Params = Record<string, string | number>;

/** Every locale the site is meant to ship, in switcher order, with its name in its own language. */
export const LOCALES = [
	{ code: 'en', name: 'English' },
	{ code: 'de', name: 'Deutsch' },
	{ code: 'es', name: 'Español' },
	{ code: 'fr', name: 'Français' },
	{ code: 'it', name: 'Italiano' },
	{ code: 'nl', name: 'Nederlands' },
	{ code: 'pl', name: 'Polski' },
	{ code: 'pt-BR', name: 'Português (Brasil)' },
	{ code: 'ro', name: 'Română' },
	{ code: 'tr', name: 'Türkçe' },
	{ code: 'ru', name: 'Русский' },
	{ code: 'uk', name: 'Українська' },
	{ code: 'zh-Hans', name: '简体中文' },
	{ code: 'ja', name: '日本語' },
	{ code: 'ko', name: '한국어' }
] as const;

export type Locale = (typeof LOCALES)[number]['code'];

const files = import.meta.glob<Messages>(['./locales/*.json', '!./locales/en.json'], { import: 'default' });
const loaders: Partial<Record<string, () => Promise<Messages>>> = Object.fromEntries(
	Object.entries(files).map(([path, load]) => [path.slice('./locales/'.length, -'.json'.length), load])
);

/** Locales that have a message file, so the switcher only offers real translations. */
export const available = LOCALES.filter((l) => l.code === 'en' || loaders[l.code]);

const KEY = 'activity:locale';

function isLocale(v: string | null | undefined): v is Locale {
	return !!v && available.some((l) => l.code === v);
}

/** Best available locale for the browser's language list: exact tag, then the base language. */
export function detect(langs: readonly string[]): Locale {
	const codes = available.map((l) => l.code as string);
	for (const raw of langs) {
		const tag = raw.toLowerCase();
		const exact = codes.find((c) => c.toLowerCase() === tag);
		if (exact) return exact as Locale;
		const base = tag.split('-')[0];
		const loose = codes.find((c) => c.toLowerCase().split('-')[0] === base);
		if (loose) return loose as Locale;
	}
	return 'en';
}

function stored(): string | null {
	try {
		return globalThis.localStorage?.getItem(KEY) ?? null;
	} catch {
		return null;
	}
}

function lookup(m: Messages | undefined, key: string): string | Messages | undefined {
	let cur: string | Messages | undefined = m;
	for (const part of key.split('.')) {
		if (cur === undefined || typeof cur === 'string') return undefined;
		cur = cur[part];
	}
	return cur;
}

const pluralRules = new Map<string, Intl.PluralRules>();

class I18n {
	locale = $state<Locale>('en');
	/** Tag for Intl date/number formatting. English keeps the site's day-month-year style (en-GB). */
	intl = $derived(this.locale === 'en' ? 'en-GB' : this.locale);
	#messages = $state.raw<Messages>(en);
	#ready: Promise<void> | null = null;

	/** Pick the starting locale (saved choice, else the browser's language) and load it. Safe to call often. */
	init(): Promise<void> {
		if (typeof window === 'undefined') return Promise.resolve();
		this.#ready ??= (async () => {
			const saved = stored();
			const start = isLocale(saved) ? saved : detect(navigator.languages?.length ? navigator.languages : [navigator.language]);
			await this.#apply(start);
		})();
		return this.#ready;
	}

	/** Switch language and remember the choice in this browser. */
	async set(code: Locale) {
		try {
			globalThis.localStorage?.setItem(KEY, code);
		} catch {
			/* storage blocked: keep it for this visit only */
		}
		await this.#apply(code);
	}

	async #apply(code: Locale) {
		let msgs: Messages = en;
		if (code !== 'en') {
			try {
				msgs = (await loaders[code]?.()) ?? en;
			} catch {
				code = 'en';
			}
		}
		this.#messages = msgs;
		this.locale = code;
		if (typeof document !== 'undefined') document.documentElement.lang = code;
	}

	/** Translate `key`, filling `{name}` placeholders from `params`. Missing keys fall back to English. */
	t(key: string, params?: Params): string {
		let v = lookup(this.#messages, key);
		if (v === undefined || (typeof v !== 'string' && params?.count === undefined)) v = lookup(en, key);
		if (v !== undefined && typeof v !== 'string') {
			// Plural forms: { "one": "...", "few": "...", "other": "..." } picked by params.count.
			const n = Number(params?.count ?? 0);
			let rules = pluralRules.get(this.locale);
			if (!rules) pluralRules.set(this.locale, (rules = new Intl.PluralRules(this.locale)));
			const form = v[rules.select(n)] ?? v.other ?? (lookup(en, key) as Messages | undefined)?.other;
			v = typeof form === 'string' ? form : undefined;
		}
		if (typeof v !== 'string') return key;
		return params ? v.replace(/\{(\w+)\}/g, (m, k: string) => (k in params ? String(params[k]) : m)) : v;
	}
}

export const i18n = new I18n();

/** Shorthand for `i18n.t`. Reactive: read it in markup or `$derived` so a language switch re-renders. */
export function t(key: string, params?: Params): string {
	return i18n.t(key, params);
}

/** Split a translated string on <b>…</b> so markup can bold parts without {@html}. */
export function richParts(text: string): { text: string; bold: boolean }[] {
	return text
		.split(/(<b>.*?<\/b>)/g)
		.filter(Boolean)
		.map((s) => (s.startsWith('<b>') ? { text: s.slice(3, -4), bold: true } : { text: s, bold: false }));
}
