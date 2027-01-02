// Types and fetch helpers for the Rust API (server/src/api.rs).

export type Basis = 'measured' | 'rated' | 'reported' | 'estimated';
export type Confidence = 'high' | 'medium' | 'low';

export interface ScorePart {
	key: 'performance' | 'pacing' | 'stability' | 'graphics';
	label: string;
	weight: number;
	value: number | null;
	basis: Basis | null;
	note: string;
}

export interface Score {
	value: number | null;
	coverage: number;
	confidence: Confidence;
	/** The score on each console, on an RTX 5070 Ti; `value` is their average. Empty for rows from before 1 Jan 2027. */
	consoles?: { console: 'series-s' | 'series-x'; value: number; avg: number; median: number; low1: number; estimated: boolean; gpus: string[]; version: string | null }[];
	parts: ScorePart[];
}

export interface RepoSummary {
	key: string;
	kind: 'github' | 'gitea' | 'gitlab' | 'untracked';
	host: string;
	webUrl: string;
	untrackedReason: string | null;
	unavailableStatus: number | null;
	lastCheckedAt: string | null;
	lastEventAt: string | null;
	eventsLast7d: number;
	stars: number | null;
	forks: number | null;
	pushedAt: string | null;
}

export interface Metrics {
	fps: number | null;
	stability: number | null;
	graphics: number | null;
	story: number | null;
}

export interface ConsoleFps {
	console: 'series-s' | 'series-x';
	fps: number;
	ours: boolean;
	/** An RTX 5070 Ti estimate for a build with no fair run. Shown with "≈". */
	estimated?: boolean;
	/** The average of the build's fair runs, each converted to an RTX 5070 Ti. Shown with "=". */
	averaged?: boolean;
	note?: string;
}

export interface BuildSummary {
	id: string;
	rank?: number;
	name: string;
	author: string;
	avatarUrl: string | null;
	vendors: ('nvidia' | 'amd')[];
	os: string;
	summary: string;
	status: string | null;
	verified: boolean;
	reportedScore: number | null;
	metrics: Metrics | null;
	score: Score | null;
	scoreDelta: number | null;
	/** What the old test gave a build with no fair run yet; null once it has one. History, never ranked. */
	oldTestScore?: number | null;
	benchmark: { gpu: string | null; avgFps: number | null; totalFrames: number | null; referenceRig: boolean } | null;
	lowEnd: { rank: number; score: number | null } | null;
	/** Internal render size by default when below the game's own ("540p"); null otherwise. */
	renderRes: string | null;
	/** Average FPS per console profile: our own bench (`ours`) or another tester's benchmark on their PC. */
	consoleFps: ConsoleFps[] | null;
	/** The fair test's notes: what the build's own default config does that the console does not, the score's basis,
	 * and the fidelity points taken off. Null when there are none. */
	fair: FairNotes | null;
	repo: RepoSummary | null;
	repoUrl: string | null;
	releasesUrl: string | null;
	repoHost: string | null;
	imageCount: number;
	updatedAt: string;
	createdAt: string;
	removedAt: string | null;
	removedNote: string | null;
}

export interface ActivityEvent {
	id: string;
	repoKey: string;
	kind: 'commit' | 'release' | 'tag' | 'fork';
	actor: string | null;
	title: string;
	body: string | null;
	url: string | null;
	createdAt: string;
	seenAt: string;
	timeIsEstimate: boolean;
	buildId: string | null;
	buildName: string | null;
}

export interface SyncState {
	enabled: boolean;
	intervalSeconds: number;
	lastRun: {
		startedAt: string;
		finishedAt: string | null;
		reposChecked: number;
		eventsAdded: number;
		errors: string[];
	} | null;
	trackedRepos: number;
	untrackedRepos: number;
	seededFrom: string | null;
}

export interface Overview {
	/** When a score last changed on the site. */
	scoresUpdatedAt: string | null;
	counts: {
		builds: number;
		verified: number;
		estimated: number;
		benchmarked: number;
		highConfidence: number;
		retired: number;
		eventsLast7d: number;
		reposActiveLast7d: number;
	};
	bestVerified: Record<'nvidia' | 'amd', { id: string; name: string; score: number | null } | null>;
	progress: Progress;
	builds: BuildSummary[];
	recentActivity: ActivityEvent[];
	sync: SyncState;
}

export interface ProgressDay {
	date: string;
	nvidia: { score: number; id: string; name: string } | null;
	amd: { score: number; id: string; name: string } | null;
}

export interface Progress {
	days: ProgressDay[];
	rescores: { date: string; key: string }[];
}

export interface Snapshot {
	id: number;
	recordedAt: string;
	source: string;
	sourceRef: string | null;
	editor: string | null;
	reason: string | null;
	reportedScore: number | null;
	status: string;
	verified: boolean;
	fps: number | null;
	stability: number | null;
	graphics: number | null;
	story: number | null;
	derivedScore: number | null;
	/** A result from the old test: history, not comparable with fair-test scores. */
	oldTest?: boolean;
}

export interface Benchmark {
	id: number;
	recordedAt: string;
	source: string;
	title: string | null;
	verdict: string | null;
	gpu: string | null;
	cpu: string | null;
	ram: string | null;
	resolution: string | null;
	upscaling: string | null;
	frameGen: string | null;
	rayTracing: string | null;
	consoleProfile: string | null;
	targetFps: number | null;
	avgFps: number | null;
	medianFps: number | null;
	low1Fps: number | null;
	low01Fps: number | null;
	minFps: number | null;
	maxFps: number | null;
	totalFrames: number | null;
	medianMs: number | null;
	p90Ms: number | null;
	p95Ms: number | null;
	p99Ms: number | null;
	over50Ms: number | null;
	over100Ms: number | null;
	longestMs: number | null;
	duration: string | null;
	note: string | null;
	sample: 'full' | 'small' | 'none';
	referenceRig: boolean;
	detail: {
		specs?: Record<string, string>;
		vramGrowth?: { subtitle?: string; budgetGb?: number; minY?: number; maxY?: number; points: { label: string; gb: number }[] };
		/** RAM (the game's working set) and VRAM every few seconds of a run, in GB. */
		memoryTimeline?: { subtitle?: string; budgetGb?: number | null; points: { label: string; vramGb?: number; ramGb?: number }[] };
		memory?: {
			peakVramMb?: number | string;
			avgVramMb?: number | string;
			budgetVramMb?: number | string;
			peakRamMb?: number | string;
			avgRamMb?: number | string;
			privateRamMb?: number | string;
			commitPeakMb?: number | string;
			minFreeRamMb?: number | string;
			note?: string;
		};
		/** The same scene run with ray tracing on and off. */
		rayTracing?: {
			mode?: string;
			onFps?: number;
			offFps?: number;
			onMedianMs?: number;
			offMedianMs?: number;
			onP99Ms?: number;
			offP99Ms?: number;
			onVramMb?: number;
			offVramMb?: number;
			note?: string;
		};
		memoryTables?: Record<string, unknown>;
		performance?: { footerLeft?: string; footerRight?: string };
		frameTimeSubtitle?: string;
		/** The same bench run by other testers on their own PCs. Shown under "PC 2", "PC 3"...; never scored. */
		otherRuns?: OtherRun[];
		/** The same kit run's pass on the other console (Series X beside Series S). Shown only, never scored. */
		pair?: OtherRun;
	} | null;
}

/** Another tester's run of the bench: the flat `Benchmark` figures it has, plus its own detail. */
export type OtherRun = Partial<Omit<Benchmark, 'id' | 'detail' | 'sample' | 'referenceRig'>> & {
	/** A run from the old test (the build's own settings, before 11 Dec 2026), ours or a tester's. */
	oldTest?: boolean;
	/** The same kit run's pass on the other console. */
	pair?: OtherRun;
	detail?: Pick<NonNullable<Benchmark['detail']>, 'memory' | 'rayTracing' | 'frameTimeSubtitle'>;
};

export interface RepoStat {
	observedAt: string;
	stars: number | null;
	forks: number | null;
	openIssues: number | null;
	watchers: number | null;
	pushedAt: string | null;
}

export interface BuildDetail extends BuildSummary {
	details: string;
	pros: string[];
	cons: string[];
	history: Snapshot[];
	benchmarks: Benchmark[];
	images: { url: string; caption: string | null }[];
	repoDetail: (RepoSummary & { owner: string; name: string; lastOkAt: string | null; lastError: string | null }) | null;
	repoStats: RepoStat[];
	events: ActivityEvent[];
}

export interface ActivityPage {
	events: ActivityEvent[];
	nextBefore: string | null;
	nextBeforeId: string | null;
	repos: { key: string; buildId: string | null; buildName?: string; retired?: boolean; kind: string; host: string; webUrl: string; untrackedReason: string | null; lastOkAt: string | null; lastError: string | null }[];
	sync: SyncState;
}

/** A repo whose Discord review channel is open (server/src/review.rs). No score or links yet. */
export interface ReviewRepo {
	/** "owner/repo", lower case as Discord names the channel. */
	name: string;
	owner: string;
	repo: string;
	position: number;
	/** When the review channel was made, if the bot sent it. */
	openedAt: string | null;
	/** First sync that listed the repo. */
	firstSeenAt: string;
}

export interface ReviewList {
	repos: ReviewRepo[];
	/** Last time the Discord bot sent the list; null before the first sync. */
	syncedAt: string | null;
}

export interface FairNotes {
	defaultConfig?: string[];
	/** Each fidelity penalty and why. */
	points?: string[];
	/** Parts of the score we set by hand, and why. */
	adjustments?: string[];
	basis?: string;
	/** No fair run yet: only old-test results, which give no score. */
	oldTest?: boolean;
	/** Imported history rows before this moment are old-test results a fair run replaced. */
	oldTestUntil?: string;
	/** The old-test FPS that fair run replaced. */
	oldTestFps?: number;
	/** The 4-gate runtime-integrity check: G1 pipelines, G2 ray-tracing geometry, G3 present sync, G4 loops and mesh. */
	integrity?: Integrity;
}

export type GateResult = 'pass' | 'fail' | 'hold' | 'unverified';
export type Gate = 'g0' | 'g1' | 'g2' | 'g3' | 'g4' | 'g5' | 'g6';

export interface Integrity {
	gates: Partial<Record<'g1' | 'g2' | 'g3' | 'g4', GateResult>>;
	overall?: 'pass' | 'reject' | 'hold';
	/** The version or commit the gates were checked on. */
	version?: string;
	checkedBy?: string;
	notes?: string[];
	/** The gate rules v4 (1 Jan 2027), used for the score in place of the 4 gates above. */
	v4?: {
		gates: Partial<Record<Gate, GateResult>>;
		overall?: 'pass' | 'reject' | 'hold';
		track?: 'strict-parity' | 'native-enhanced';
		version?: string;
		checkedBy?: string;
		notes?: string[];
	};
}

export interface Method {
	weights: { key: string; label: string; weight: number; how: string }[];
	targetFps: number;
	minFramesForPacing: number;
	referenceGpu: string;
	/** No build scores above this. */
	confidence: Record<Confidence, string>;
	minimumCoverage: number;
	testRigs: { primary: string; lowEnd: string };
	importedFrom: { repo: string; commit: string; liveSite: string };
	sync: SyncState;
}

export class ApiError extends Error {
	constructor(
		public status: number,
		message: string
	) {
		super(message);
	}
}

// In the static preview build the API is a snapshot of JSON files next to the page.
function previewFile(path: string): string {
	const [p, q = ''] = path.split('?');
	if (p === '/builds' && q.includes('removed')) return 'builds-all.json';
	if (p.startsWith('/builds/')) return `builds/${p.slice(8)}.json`;
	return `${p.slice(1)}.json`;
}

async function previewActivity<T>(fetcher: typeof fetch, path: string): Promise<T> {
	const res = await fetcher('./data/activity.json');
	const all = await res.json();
	const q = new URLSearchParams(path.split('?')[1] ?? '');
	let ev = all.events as { id: string; buildId: string | null; kind: string; createdAt: string }[];
	if (q.get('build')) ev = ev.filter((e) => e.buildId === q.get('build'));
	if (q.get('kind')) ev = ev.filter((e) => e.kind === q.get('kind'));
	if (q.get('before')) {
		const before = q.get('before')!;
		const beforeId = q.get('beforeId');
		ev = ev.filter((e) => e.createdAt < before || (beforeId !== null && e.createdAt === before && e.id < beforeId));
	}
	const limit = Number(q.get('limit') ?? 50);
	const events = ev.slice(0, limit);
	const last = ev.length > limit ? events[events.length - 1] : null;
	return { ...all, events, nextBefore: last?.createdAt ?? null, nextBeforeId: last?.id ?? null } as T;
}

export async function api<T>(fetcher: typeof fetch, path: string): Promise<T> {
	let res: Response;
	if (__PREVIEW__ && path.startsWith('/activity')) return previewActivity<T>(fetcher, path);
	try {
		res = await fetcher(__PREVIEW__ ? `./data/${previewFile(path)}` : `/api${path}`);
	} catch {
		throw new ApiError(0, "Can't reach the actiVIty server. Check your connection and reload.");
	}
	if (!res.ok) {
		let msg = `The server answered ${res.status}.`;
		try {
			msg = (await res.json()).error ?? msg;
		} catch {
			/* not JSON */
		}
		throw new ApiError(res.status, msg);
	}
	return res.json() as Promise<T>;
}
