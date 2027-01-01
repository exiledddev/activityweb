//! The actiVIty score: a published, weighted mean of sub-scores.
//!
//! BuildWatch typed one 0-100 number by hand. Here every part of the score says where it
//! came from, parts that were never measured are left out (not guessed), and the share of
//! the weight that *was* measured is reported as `coverage`.

use serde::Serialize;

use crate::cards::OnConsole;

/// Frames per second a build must average for full performance marks: the console's own 30 FPS
/// (the fair test still asks every build for 60 so faster builds are not held back by the cap).
pub const TARGET_FPS: f64 = 30.0;
/// Below this many logged frames a frame-time log is too small to judge pacing.
pub const MIN_FRAMES_FOR_PACING: i64 = 1000;
/// The fair test's reference PC. FPS from other rigs is flagged as not comparable.
pub const REFERENCE_GPU: &str = "5050";
/// Rows that went live from this moment on are scored by the console formula ([`compute`]); older ones, and every row
/// without numbers for it, keep the formula they were shown with ([`compute_before`]).
pub const CONSOLES_FROM: &str = "2027-01-02";

#[derive(Serialize, Clone, Copy)]
pub struct Weight {
    pub key: &'static str,
    pub label: &'static str,
    pub weight: f64,
    pub how: &'static str,
}

/// Story progress was a fifth part (0.10) until 15 Dec 2026; its share went to the other four equally (+0.025 each).
/// `Inputs::story` is still read from the data and shown on build pages, but no longer scored.
///
/// Since 1 Jan 2027 performance is measured on both consoles and holds the 1% low, so frame pacing is part of it.
pub const WEIGHTS: [Weight; 3] = [
    Weight { key: "performance", label: "Performance", weight: 0.45,
        how: "How close the build stays to the console's 30 FPS on an RTX 5070 Ti, at the console's own settings: 1% low 45%, median 27.5%, average 27.5%, each capped at 30 FPS. Worked out for Series S and for Series X, then averaged. Runs on other cards are converted to an RTX 5070 Ti, with separate numbers for each console; a console without a usable run is worked out from the other." },
    Weight { weight: 0.275, ..WEIGHTS_BEFORE[2] },
    Weight { weight: 0.275, ..WEIGHTS_BEFORE[3] },
];

/// The weights until 1 Jan 2027, for the history rows from before it.
pub const WEIGHTS_BEFORE: [Weight; 4] = [
    Weight { key: "performance", label: "Performance", weight: 0.325,
        how: "Average FPS in the fair test (Series S open world, the console's own settings, ray tracing at its lowest) against a 30 FPS target (the console's), capped at 100. From the benchmark log when there is one, otherwise an estimate. Since 29 Dec 2026 newer runs are a Freecam flight over the city with the console's own ray tracing instead." },
    Weight { key: "pacing", label: "Frame pacing", weight: 0.125,
        how: "Share of frames delivered in under 50 ms, averaged over every Series S open-world frame-time log of the build (ours and testers'), each with at least 1,000 frames. Freecam flights and open-world runs are never averaged together." },
    Weight { key: "stability", label: "Stability", weight: 0.275,
        how: "Tester rating of crashes, freezes and hitches over longer play. A crash or freeze in the fair test's runs lowers it." },
    // Key kept as "graphics" (the database column and API field); what it holds is now fidelity.
    Weight { key: "graphics", label: "Fidelity", weight: 0.275,
        how: "How faithfully the build draws what the console's settings ask for: 100, less points for every shortcut. Its default config costs points even where the fair test switches it off (-10 for rendering below the console's 720p, -3 for each other unfair default), and so does what the fair test found (settings not held, switches given back, dropped draws, replacement shaders, its own picture changes left on). Since 1 Jan 2027 a failed gate of the gate rules v4 costs -9 each for G1 (draws or materials left out for good) and G2 (ray-tracing geometry missed), -6 for G4 (mesh dispatches cut short or loop caps), -6 once for G3 and G5 (frames shown before their work is done, or counted wrongly), and G6 (unfair defaults) at least 6 with the default-config points. A build that fails G0 (where its source and files come from) is not on the site." },
];

#[derive(Default, Clone)]
pub struct BenchInput {
    pub avg_fps: Option<f64>,
    pub total_frames: Option<i64>,
    pub over50_ms: Option<i64>,
    pub gpu: Option<String>,
}

#[derive(Default, Clone)]
pub struct Inputs {
    pub fps: Option<f64>,
    pub stability: Option<f64>,
    pub graphics: Option<f64>,
    /// Still read and shown on build pages; not scored since 15 Dec 2026.
    #[allow(dead_code)]
    pub story: Option<f64>,
    pub verified: bool,
    pub bench: Option<BenchInput>,
    /// Frame-time logs of the build's Series S open-world runs, ours and testers' (total frames, frames over 50 ms):
    /// only real per-frame logs of at least [`MIN_FRAMES_FOR_PACING`] frames. Pacing is their average (15 Dec 2026).
    pub pacing_runs: Vec<(i64, i64)>,
    /// The scored run's `pacingEstimate` (0-100): used only when there is no usable frame-time log.
    pub pacing_estimate: Option<f64>,
    /// Series S and Series X on an RTX 5070 Ti. With them the console formula is used.
    pub consoles: Option<[OnConsole; 2]>,
}

#[derive(Serialize, Clone)]
pub struct Part {
    pub key: &'static str,
    pub label: &'static str,
    pub weight: f64,
    /// 0-100, or None when not measured.
    pub value: Option<f64>,
    /// measured (from a log) | rated (a tester's judgement) | reported (by the tester or developer)
    pub basis: Option<&'static str>,
    pub note: String,
}

#[derive(Serialize, Clone)]
pub struct Score {
    /// None when less than half of the weight could be measured.
    pub value: Option<i64>,
    /// The unrounded score (two decimals): breaks ties between builds on the same whole score.
    pub exact: Option<f64>,
    pub coverage: f64,
    pub confidence: &'static str,
    pub parts: Vec<Part>,
    /// The score on each console; `value` is their average. Empty for rows from before 1 Jan 2027.
    pub consoles: Vec<ConsoleScore>,
}

#[derive(Serialize, Clone)]
pub struct ConsoleScore {
    pub value: i64,
    #[serde(flatten)]
    pub on: OnConsole,
}

fn clamp100(v: f64) -> f64 {
    v.clamp(0.0, 100.0)
}

fn rated(v: Option<f64>, what: &str) -> (Option<f64>, Option<&'static str>, String) {
    match v {
        Some(v) => (Some(clamp100(v)), Some("rated"), format!("{v}% {what}.")),
        None => (None, None, "Not measured.".to_string()),
    }
}

/// The weighted parts, the unrounded score (None below half of the weight) and the share measured.
fn add_up(parts: Vec<(Option<f64>, Option<&'static str>, String)>, weights: &[Weight]) -> (Vec<Part>, Option<f64>, f64) {
    let (mut sum, mut wsum) = (0.0, 0.0);
    let parts = parts.into_iter().zip(weights).map(|((value, basis, note), w)| {
        if let Some(v) = value {
            sum += v * w.weight;
            wsum += w.weight;
        }
        Part { key: w.key, label: w.label, weight: w.weight, value: value.map(|v| (v * 10.0).round() / 10.0), basis, note }
    }).collect();
    (parts, (wsum >= 0.5).then(|| (sum / wsum * 100.0).round() / 100.0), (wsum * 100.0).round() / 100.0)
}

/// The score: each console against its 30 FPS, averaged, with the stability and fidelity ratings.
pub fn compute(i: &Inputs) -> Score {
    let Some(on) = &i.consoles else { return compute_before(i) };
    let part = |speed: f64| {
        let note = on.iter().map(|c| format!("{} {}{:.0} FPS, 1% low {:.0}", if c.console == "series-s" { "Series S" } else { "Series X" },
            if c.estimated { "about " } else { "" }, c.fps.avg, c.fps.low1)).collect::<Vec<_>>().join("; ");
        let basis = if on.iter().all(|c| c.estimated) { "estimated" } else { "measured" };
        add_up(vec![
            (Some(speed), Some(basis), format!("{note}. On an {}, against the console's 30 FPS.", crate::cards::reference())),
            rated(i.stability, "stability rating from the tester"),
            rated(i.graphics, "fidelity in the fair test"),
        ], &WEIGHTS)
    };
    let speeds = [on[0].fps.speed(), on[1].fps.speed()];
    let (parts, exact, coverage) = part((speeds[0] + speeds[1]) / 2.0);
    let consoles = on.iter().zip(speeds).filter_map(|(c, s)| Some(ConsoleScore { value: part(s).1?.round() as i64, on: c.clone() })).collect();
    let own = on.iter().filter(|c| !c.estimated).count();
    let confidence = match own {
        2 if i.verified && coverage >= 0.9 => "high",
        1.. if coverage >= 0.65 => "medium",
        _ => "low",
    };
    Score { value: exact.map(|e| e.round() as i64), exact, coverage, confidence, parts, consoles }
}

/// The formula until 1 Jan 2027: average FPS and frame pacing on the fair test's own PC.
fn compute_before(i: &Inputs) -> Score {
    let mut parts = Vec::with_capacity(4);

    // Performance
    let (perf, perf_basis, perf_note) = match (&i.bench, i.fps) {
        (Some(b), _) if b.avg_fps.is_some() => {
            let fps = b.avg_fps.unwrap();
            let rig = b.gpu.clone().unwrap_or_default();
            let note = if rig.is_empty() || rig.contains(REFERENCE_GPU) {
                format!("{fps:.1} FPS average in the benchmark log.")
            } else {
                format!("{fps:.1} FPS average, measured on {rig}, not the fair test's reference RTX 5050 Laptop, so it is not directly comparable.")
            };
            (Some(clamp100(fps / TARGET_FPS * 100.0)), Some("measured"), note)
        }
        (_, Some(fps)) => (
            Some(clamp100(fps / TARGET_FPS * 100.0)),
            Some("reported"),
            format!("{fps} FPS, reported or estimated. No benchmark log."),
        ),
        _ => (None, None, "Not measured.".to_string()),
    };
    parts.push((perf, perf_basis, perf_note));

    // Frame pacing: the average of every usable frame-time log, ours and testers'.
    let logs: Vec<(i64, i64)> = i.pacing_runs.iter().copied().filter(|(t, o)| *t >= MIN_FRAMES_FOR_PACING && *o >= 0 && o <= t).collect();
    let pacing = if !logs.is_empty() {
        let avg = logs.iter().map(|(t, o)| (1.0 - *o as f64 / *t as f64) * 100.0).sum::<f64>() / logs.len() as f64;
        let frames: i64 = logs.iter().map(|(t, _)| t).sum();
        let over: i64 = logs.iter().map(|(_, o)| o).sum();
        (
            Some(clamp100(avg)),
            Some("measured"),
            if logs.len() == 1 {
                format!("{} of {} frames took longer than 50 ms.", fmt_int(over), fmt_int(frames))
            } else {
                format!("Average of {} frame-time logs: {} of {} frames took longer than 50 ms.", logs.len(), fmt_int(over), fmt_int(frames))
            },
        )
    } else if let (Some(e), Some(_)) = (i.pacing_estimate, &i.bench) {
        (Some(clamp100(e)), Some("estimated"), "Estimated: this run has no per-frame log.".to_string())
    } else { match &i.bench {
        Some(BenchInput { total_frames: Some(t), over50_ms: Some(o), .. }) if *t >= MIN_FRAMES_FOR_PACING => (
            Some(clamp100((1.0 - *o as f64 / *t as f64) * 100.0)),
            Some("measured"),
            format!("{} of {} frames took longer than 50 ms.", fmt_int(*o), fmt_int(*t)),
        ),
        Some(BenchInput { total_frames: Some(t), .. }) => (
            None,
            None,
            format!("Not measured: the log has {} frames, fewer than {}.", fmt_int(*t), fmt_int(MIN_FRAMES_FOR_PACING)),
        ),
        _ => (None, None, "Not measured: no frame-time log.".to_string()),
    } };
    parts.push(pacing);

    parts.push(rated(i.stability, "stability rating from the tester"));
    parts.push(rated(i.graphics, "fidelity in the fair test"));

    let (parts, exact, coverage) = add_up(parts, &WEIGHTS_BEFORE);
    let value = exact.map(|e| e.round() as i64);
    let pacing_measured = parts[1].value.is_some();
    let confidence = if i.verified && pacing_measured && coverage >= 0.9 {
        "high"
    } else if i.verified && coverage >= 0.65 {
        "medium"
    } else {
        "low"
    };
    Score { value, exact, coverage, confidence, parts, consoles: vec![] }
}

/// No score: the build has only old-test results, which are kept as history.
pub fn unscored() -> Score {
    Score { value: None, exact: None, coverage: 0.0, confidence: "low", parts: vec![], consoles: vec![] }
}

pub fn fmt_int(n: i64) -> String {
    let s = n.abs().to_string();
    let mut out = String::new();
    for (i, c) in s.chars().enumerate() {
        if i > 0 && (s.len() - i) % 3 == 0 {
            out.push(',');
        }
        out.push(c);
    }
    if n < 0 { format!("-{out}") } else { out }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn leaves_out_unmeasured_parts() {
        let s = compute(&Inputs { fps: Some(15.0), stability: Some(80.0), graphics: Some(90.0), story: None, verified: true, bench: None, pacing_runs: vec![], pacing_estimate: None, consoles: None });
        // perf 50*.325 + stab 80*.275 + fidelity 90*.275 = 16.25 + 22 + 24.75 = 63 over .875
        assert_eq!(s.value, Some(72));
        assert_eq!(s.coverage, 0.88);
        assert_eq!(s.confidence, "medium");
    }

    #[test]
    fn no_cap_below_100() {
        let s = compute(&Inputs { fps: Some(30.0), stability: Some(95.0), graphics: Some(100.0), story: None, verified: true, bench: None, pacing_runs: vec![], pacing_estimate: None, consoles: None });
        assert_eq!(s.value, Some(98));
    }

    #[test]
    fn small_logs_do_not_count_for_pacing() {
        let s = compute(&Inputs {
            fps: Some(21.0), stability: Some(80.0), graphics: Some(92.0), story: None, verified: true,
            bench: Some(BenchInput { avg_fps: Some(21.0), total_frames: Some(8), over50_ms: Some(4), gpu: None }),
            pacing_runs: vec![(8, 4)],
            pacing_estimate: None, consoles: None,
        });
        assert!(s.parts[1].value.is_none());
    }

    #[test]
    fn too_little_data_gives_no_score() {
        let s = compute(&Inputs { fps: None, stability: Some(50.0), graphics: None, story: Some(10.0), verified: false, bench: None, pacing_runs: vec![], pacing_estimate: None, consoles: None });
        assert_eq!(s.value, None);
        assert_eq!(s.confidence, "low");
    }

    #[test]
    fn averages_testers_frame_time_logs() {
        let s = compute(&Inputs {
            fps: Some(15.0), stability: Some(80.0), graphics: Some(90.0), story: None, verified: false, bench: None,
            pacing_runs: vec![(10_000, 100), (20_000, 2_000), (900, 0)],
            pacing_estimate: None, consoles: None,
        });
        // (99 + 90) / 2; the 900-frame log is too small
        assert_eq!(s.parts[1].value, Some(94.5));
        assert_eq!(s.coverage, 1.0);
    }

    #[test]
    fn uses_an_estimate_only_without_a_log() {
        let bench = || Some(BenchInput { avg_fps: Some(21.6), total_frames: None, over50_ms: None, gpu: None });
        let est = compute(&Inputs { fps: None, stability: Some(90.0), graphics: Some(80.0), story: None, verified: false,
            bench: bench(), pacing_runs: vec![], pacing_estimate: Some(91.0), consoles: None });
        assert_eq!(est.parts[1].value, Some(91.0));
        assert_eq!(est.parts[1].basis, Some("estimated"));
        let log = compute(&Inputs { fps: None, stability: Some(90.0), graphics: Some(80.0), story: None, verified: false,
            bench: bench(), pacing_runs: vec![(10_000, 100)], pacing_estimate: Some(50.0), consoles: None });
        assert_eq!(log.parts[1].value, Some(99.0));
    }

    #[test]
    fn both_consoles_count_the_same() {
        let run = |c: &str, avg: f64, low: f64| serde_json::json!({ "console": c, "gpu": "RTX 5070 Ti", "avg": avg, "median": avg, "low1": low });
        let score = |runs: serde_json::Value, verified| compute(&Inputs { stability: Some(80.0), graphics: Some(60.0), verified,
            consoles: crate::cards::consoles(&crate::cards::clean(&runs).unwrap()), ..Default::default() });
        let s = score(serde_json::json!([run("series-s", 60.0, 30.0), run("series-x", 30.0, 15.0)]), true);
        // Series S 45 + 38.5, Series X 0.45 * 77.5 + 38.5
        assert_eq!(s.consoles.iter().map(|c| c.value).collect::<Vec<_>>(), [84, 73]);
        assert_eq!((s.exact, s.confidence, s.parts.len()), (Some(78.44), "high", 3));
        assert_eq!(score(serde_json::json!([run("series-s", 60.0, 30.0)]), true).confidence, "medium");
    }

    #[test]
    fn formats_thousands() {
        assert_eq!(fmt_int(13499), "13,499");
        assert_eq!(fmt_int(999), "999");
    }
}
