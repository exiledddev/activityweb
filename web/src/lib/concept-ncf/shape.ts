// Concept/ncf: measured shapes ported from nativecomputeWeb (discord-launch) assets/js/shape.js.
// Each action re-runs on resize and once the fonts have loaded.

type Pt = [number, number, number];

const f = (v: number) => v.toFixed(2);

/** A closed path through the points, each corner rounded by its own radius. */
export function rounded(pts: Pt[]): string {
	const n = pts.length;
	let d = '';
	for (let i = 0; i < n; i++) {
		const [vx, vy, r] = pts[i];
		const [px, py] = pts[(i - 1 + n) % n];
		const [nx, ny] = pts[(i + 1) % n];
		const lp = Math.hypot(vx - px, vy - py);
		const ln = Math.hypot(nx - vx, ny - vy);
		const ix = (vx - px) / lp, iy = (vy - py) / lp, ox = (nx - vx) / ln, oy = (ny - vy) / ln;
		const turn = Math.acos(Math.max(-1, Math.min(1, ix * ox + iy * oy)));
		if (!r || turn < 1e-4) {
			d += `${i ? 'L' : 'M'}${f(vx)} ${f(vy)} `;
			continue;
		}
		const tn = Math.tan(turn / 2);
		let t = r * tn, rad = r;
		const tmax = Math.min(lp, ln) / 2;
		if (t > tmax) {
			t = tmax;
			rad = t / tn;
		}
		const sweep = ix * oy - iy * ox > 0 ? 1 : 0;
		d += `${i ? 'L' : 'M'}${f(vx - ix * t)} ${f(vy - iy * t)} A${f(rad)} ${f(rad)} 0 0 ${sweep} ${f(vx + ox * t)} ${f(vy + oy * t)} `;
	}
	return d + 'Z';
}

function watch(node: HTMLElement, run: () => void) {
	let frame = 0;
	const go = () => {
		cancelAnimationFrame(frame);
		frame = requestAnimationFrame(run);
	};
	const ro = new ResizeObserver(go);
	ro.observe(node);
	window.addEventListener('resize', go);
	document.fonts?.ready.then(go);
	go();
	return {
		update: go,
		destroy() {
			cancelAnimationFrame(frame);
			ro.disconnect();
			window.removeEventListener('resize', go);
		}
	};
}

/** Pill + orb joined by a liquid neck (site .btn goo). */
export function goo(btn: HTMLElement) {
	return watch(btn, () => {
		const pill = btn.querySelector<HTMLElement>('.nc-pill');
		const orb = btn.querySelector<HTMLElement>('.nc-orb');
		if (!pill || !orb) return;
		const H = pill.offsetHeight, r = H / 2, Wp = pill.offsetWidth;
		const D = orb.offsetWidth, r2 = D / 2;
		if (!H || !D) return;
		const c1 = [Wp - r, r], c2 = [orb.offsetLeft + r2, r];
		const d = c2[0] - c1[0];
		const rf = Math.max(6, r * 0.62);
		const bx = c1[0] + ((r + rf) / (r + rf + r2 + rf)) * d;
		const by = r - Math.sqrt(Math.max(0, (r + rf) ** 2 - (bx - c1[0]) ** 2));
		const t = (c: number[], rr: number) => {
			const len = Math.hypot(bx - c[0], by - c[1]);
			return [c[0] + ((bx - c[0]) * rr) / len, c[1] + ((by - c[1]) * rr) / len];
		};
		const t1 = t(c1, r), t2 = t(c2, r2);
		const W = orb.offsetLeft + D;
		const p = (q: number[]) => `${f(q[0])} ${f(q[1])}`;
		const m = (q: number[]) => [q[0], H - q[1]];
		const path = `M${r} 0 L${c1[0]} 0 A${r} ${r} 0 0 1 ${p(t1)} A${rf} ${rf} 0 0 0 ${p(t2)} A${r2} ${r2} 0 1 1 ${p(m(t2))} A${rf} ${rf} 0 0 0 ${p(m(t1))} A${r} ${r} 0 0 1 ${c1[0]} ${H} L${r} ${H} A${r} ${r} 0 0 1 ${r} 0 Z`;
		let svg = btn.querySelector<SVGSVGElement>('svg.nc-goo');
		if (!svg) {
			svg = document.createElementNS('http://www.w3.org/2000/svg', 'svg');
			svg.setAttribute('class', 'nc-goo');
			svg.setAttribute('aria-hidden', 'true');
			btn.prepend(svg);
		}
		svg.setAttribute('width', String(W));
		svg.setAttribute('height', String(H));
		svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
		svg.innerHTML = `<path d="${path}" fill="var(--fill)"/>`;
		btn.classList.add('goo-on');
	});
}

/** The slanted slab edge above and below the dark zone. */
export function edge(el: HTMLElement) {
	return watch(el, () => {
		const svg = el.querySelector('svg');
		const W = el.clientWidth, H = el.clientHeight;
		if (!svg || !W || !H) return;
		const k = (H - 4) / 78, u = W / 637;
		const y = (v: number) => H - v * k, x = (v: number) => W - v * u;
		const slab = rounded([
			[W, H + 40, 0], [W, y(43), 0], [x(312), y(43), 22 * k], [x(372), y(23), 5 * k], [x(382), y(23), 3 * k],
			[x(382), y(78), 4 * k], [0, y(26), 0], [0, H + 40, 0]
		]);
		svg.setAttribute('viewBox', `0 0 ${W} ${H}`);
		svg.innerHTML = `<path d="${slab}" fill="var(--nc-zone)"/>`;
	});
}

/** Three cards cut as one slanted band (site .pband). */
export function pband(band: HTMLElement) {
	return watch(band, () => {
		const cs = getComputedStyle(band);
		const phone = window.innerWidth < 900;
		const S = parseFloat(cs.getPropertyValue('--s')) || 46, G = parseFloat(cs.getPropertyValue('--g')) || 12;
		const V = parseFloat(cs.getPropertyValue('--v')) || 30, GV = parseFloat(cs.getPropertyValue('--gv')) || 10;
		const R = 32, r = 20;
		const cards = [...band.querySelectorAll<HTMLElement>('.nc-pc')];
		cards.forEach((el, i) => {
			const W = el.offsetWidth, H = el.offsetHeight;
			const first = i === 0, last = i === cards.length - 1;
			const pts: Pt[] = phone
				? [[0, first ? 0 : V + GV, first ? R : r], [W, first ? 0 : GV, first ? R : r], [W, last ? H : H - V, last ? R : r], [0, H, last ? R : r]]
				: [[first ? 0 : S + G, 0, first ? R : r], [W, 0, last ? R : r], [last ? W : W - S, H, last ? R : r], [first ? 0 : G, H, first ? R : r]];
			el.style.clipPath = `path("${rounded(pts)}")`;
		});
	});
}

/** A card with a notch cut around the button sitting in its bottom-left corner (site data-shape="34 bl"). */
export function notch(el: HTMLElement, R = 34) {
	return watch(el, () => {
		const nb = el.parentElement?.querySelector<HTMLElement>('.nc-nbtn');
		const orb = nb?.querySelector<HTMLElement>('.nc-orb');
		const w = el.offsetWidth, h = el.offsetHeight;
		if (!orb) {
			el.style.clipPath = `path("${rounded([[0, 0, R], [w, 0, R], [w, h, R], [0, h, R]])}")`;
			return;
		}
		const er = el.getBoundingClientRect(), or = orb.getBoundingClientRect();
		const g = 12, rc = 18;
		const rho = or.width / 2, cx = or.left + rho - er.left, cy = or.top + rho - er.top;
		const Ro = rho + g, y0 = cy - Ro;
		const dl = Math.hypot(0.55, 1), dx = 0.55 / dl, dy = 1 / dl;
		const px = cx + dy * Ro, py = cy - dx * Ro;
		const qx = px + ((h - py) * dx) / dy;
		const th = Math.PI - Math.atan2(dy, dx);
		const t = rc / Math.tan(th / 2);
		const ax = qx - dx * t, ay = h - dy * t, bx = qx + t;
		const d = [
			`M0 ${R}`, `A${R} ${R} 0 0 1 ${R} 0`, `L${f(w - R)} 0`, `A${R} ${R} 0 0 1 ${f(w)} ${R}`, `L${f(w)} ${f(h - R)}`, `A${R} ${R} 0 0 1 ${f(w - R)} ${f(h)}`,
			`L${f(bx)} ${f(h)}`, `A${rc} ${rc} 0 0 1 ${f(ax)} ${f(ay)}`, `L${f(px)} ${f(py)}`, `A${f(Ro)} ${f(Ro)} 0 0 0 ${f(cx)} ${f(y0)}`,
			`L${rc} ${f(y0)}`, `A${rc} ${rc} 0 0 1 0 ${f(y0 - rc)}`, 'Z'
		].join(' ');
		el.style.clipPath = `path("${d}")`;
	});
}

/**
 * Stacked uppercase lines (.nc-hl) sized so the widest fills the box (up to max px),
 * then the shorter ones stretched to the same width (site h1.fit).
 */
export function fitLines(h: HTMLElement, max = 108) {
	let opts = max;
	const a = watch(h, () => {
		const ls = [...h.querySelectorAll<HTMLElement>('.nc-hl')];
		if (!ls.length) return;
		ls.forEach((l) => ((l.style.transform = ''), (l.style.margin = '')));
		h.style.fontSize = '100px';
		const W = h.clientWidth;
		const widest = Math.max(...ls.map((l) => l.getBoundingClientRect().width));
		if (!W || !widest) return;
		const fs = Math.min(opts, (100 * W) / widest);
		h.style.fontSize = `${fs}px`;
		const ws = ls.map((l) => l.getBoundingClientRect().width);
		const top = Math.max(...ws);
		const cap = fs * 0.72;
		ls.forEach((l, i) => {
			if (top - ws[i] > 1) {
				const sx = top / ws[i], sy = sx > 1.08 ? Math.min(1.45, sx) : 1;
				const m = ((sy - 1) * cap) / 2;
				l.style.transformOrigin = '0 50%';
				l.style.transform = `scale(${sx}, ${sy})`;
				l.style.margin = `${m + fs * 0.045}px 0 ${m - fs * 0.045}px`;
			}
		});
	});
	return {
		update(next: number) {
			opts = next;
			a.update();
		},
		destroy: a.destroy
	};
}

/** One uppercase line sized to fill its box, between min and max px (site .fitw). */
export function fitWidth(h: HTMLElement, range: [number, number] = [36, 120]) {
	let [lo, hi] = range;
	const a = watch(h, () => {
		const sp = h.firstElementChild as HTMLElement | null;
		if (!sp) return;
		h.style.fontSize = '100px';
		h.style.whiteSpace = 'nowrap';
		sp.style.display = '';
		const w = sp.getBoundingClientRect().width, W = h.clientWidth;
		if (!w || !W) return;
		const fs = Math.max(lo, Math.min(hi, (100 * W) / w));
		h.style.fontSize = `${fs}px`;
		if ((100 * W) / w < lo) {
			h.style.whiteSpace = 'normal';
			sp.style.display = 'inline';
		}
	});
	return {
		update(next: [number, number]) {
			[lo, hi] = next;
			a.update();
		},
		destroy: a.destroy
	};
}
