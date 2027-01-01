// Accent colour picker state, remembered in this browser. The choice is applied as
// data-f5-accent on <html> (Framework5 accents + the extras in framework5/site.css).
// app.html applies the saved value before first paint, so there is no flash of pink.

export const ACCENTS = ['pink', 'red', 'purple', 'violet', 'blue', 'cyan', 'teal', 'green', 'lime', 'yellow', 'orange', 'white'] as const;
export type Accent = (typeof ACCENTS)[number];
export const DEFAULT_ACCENT: Accent = 'pink';

// Keep in step with the inline script in app.html.
const KEY = 'activity:accent';

function isAccent(v: unknown): v is Accent {
	return typeof v === 'string' && (ACCENTS as readonly string[]).includes(v);
}

function load(): Accent {
	try {
		const v = globalThis.localStorage?.getItem(KEY);
		return isAccent(v) ? v : DEFAULT_ACCENT;
	} catch {
		return DEFAULT_ACCENT;
	}
}

class AccentPref {
	#value = $state<Accent>(DEFAULT_ACCENT);
	constructor() {
		if (typeof window !== 'undefined') this.#value = load();
	}
	get value() {
		return this.#value;
	}
	set(v: string) {
		if (!isAccent(v)) return;
		this.#value = v;
		document.documentElement.dataset.f5Accent = v;
		try {
			if (v === DEFAULT_ACCENT) globalThis.localStorage?.removeItem(KEY);
			else globalThis.localStorage?.setItem(KEY, v);
		} catch {
			/* storage blocked: keep it for this visit only */
		}
	}
}

export const accent = new AccentPref();
