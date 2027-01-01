//! Converts FPS from any card to an RTX 5070 Ti, with separate numbers for Series S and Series X, and works out a
//! build's frame rate on both consoles from its fair runs (1 Jan 2027). The numbers are in `card_model.json`. A card
//! that is not in it is placed by its name, so a new card needs no change here.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::LazyLock;

#[derive(Deserialize)]
struct Card {
    /// Against the RTX 5070 Ti.
    speed: f64,
    s: f64,
    x: f64,
}

#[derive(Deserialize)]
struct Line {
    /// (log speed, log FPS), both against the RTX 5070 Ti, rising.
    points: Vec<(f64, f64)>,
    below: f64,
    above: f64,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Model {
    reference: String,
    cards: HashMap<String, Card>,
    name_coefficients: [f64; 10],
    reference_speed: f64,
    laptop: f64,
    line: HashMap<String, Line>,
    series_x_of_s: Fps,
    low1_of_avg: f64,
}

static MODEL: LazyLock<Model> = LazyLock::new(|| serde_json::from_str(include_str!("card_model.json")).expect("card_model.json"));

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Console {
    S,
    X,
}

#[derive(Clone, Copy, Serialize, Deserialize, Debug)]
pub struct Fps {
    pub avg: f64,
    pub median: f64,
    pub low1: f64,
}

impl Fps {
    fn map(self, o: Fps, f: impl Fn(f64, f64) -> f64) -> Fps {
        Fps { avg: f(self.avg, o.avg), median: f(self.median, o.median), low1: f(self.low1, o.low1) }
    }
    fn times(self, k: f64) -> Fps {
        self.map(self, |a, _| a * k)
    }
    /// 0-100 against the console's 30 FPS: 1% low 45%, median 27.5%, average 27.5%. Nothing extra above 30.
    pub fn speed(self) -> f64 {
        let part = |v: f64| (v / crate::score::TARGET_FPS).clamp(0.0, 1.0);
        100.0 * (0.45 * part(self.low1) + 0.275 * part(self.median) + 0.275 * part(self.avg))
    }
}

/// "NVIDIA GeForce RTX 5060 Ti 16GB" -> "RTX 5060 Ti". Anything it does not know comes back as it is, trimmed.
pub fn short_name(gpu: &str) -> String {
    let text: String = gpu.replace("(R)", " ").replace("(TM)", " ").chars().map(|c| if c.is_ascii_alphanumeric() { c.to_ascii_uppercase() } else { ' ' }).collect();
    let w: Vec<&str> = text.split_whitespace().collect();
    let digits = |s: &str, n: std::ops::RangeInclusive<usize>| n.contains(&s.len()) && s.chars().all(|c| c.is_ascii_digit());
    for (i, t) in w.iter().enumerate() {
        // "RTX 5070", "RTX5070" and "RTX 5070Ti" are all written.
        let Some(make) = ["RTX", "GTX", "RX"].into_iter().find(|m| t.starts_with(m)) else { continue };
        let (model, rest) = if t.len() > make.len() { (&t[make.len()..], &w[i + 1..]) } else if let Some(n) = w.get(i + 1) { (*n, &w[i + 2..]) } else { continue };
        let cut = model.find(|c: char| !c.is_ascii_digit()).unwrap_or(model.len());
        let (number, tail) = model.split_at(cut);
        let after: Vec<&str> = std::iter::once(tail).filter(|t| !t.is_empty()).chain(rest.iter().copied()).collect();
        let first = after.first().copied().unwrap_or_default();
        if make == "RX" {
            if !digits(number, 4..=4) { continue; }
            let kind = ["XTX", "XT", "GRE"].into_iter().find(|k| *k == first);
            let mobile = first == "M";
            return format!("RX {number}{}{}", kind.map(|k| format!(" {k}")).unwrap_or_default(), if mobile { "M" } else { "" });
        }
        if !digits(number, 3..=4) { continue; }
        let ti = first == "TI" || first == "TISUPER";
        let sup = after.get(usize::from(ti)).is_some_and(|t| *t == "SUPER") || first == "TISUPER";
        let laptop = after.iter().any(|t| matches!(*t, "LAPTOP" | "MOBILE")) || after.windows(2).any(|p| p == ["MAX", "Q"]);
        return format!("{make} {number}{}{}{}", if ti { " Ti" } else { "" }, if sup { " Super" } else { "" }, if laptop { " Laptop" } else { "" });
    }
    if w.contains(&"ARC")
        && let Some(n) = w.iter().find(|t| t.len() == 4 && matches!(t.as_bytes()[0], b'A' | b'B') && digits(&t[1..], 3..=3))
    {
        return format!("Arc {n}");
    }
    if let Some(n) = w.iter().find(|t| **t == "R9700" || (t.len() == 4 && t.ends_with('M') && digits(&t[..3], 3..=3))) {
        return n.to_string();
    }
    gpu.split_whitespace().collect::<Vec<_>>().join(" ")
}

/// Speed against the RTX 5070 Ti from the card's place in its maker's line-up.
fn speed_by_name(name: &str) -> Option<f64> {
    let laptop = name.ends_with(" Laptop");
    let base = name.trim_end_matches(" Laptop");
    let base = if base.starts_with("RX") { base.trim_end_matches('M') } else { base };
    if base != name && let Some(c) = MODEL.cards.get(base) {
        return Some(c.speed * MODEL.laptop);
    }
    let number = base.split(' ').nth(1).filter(|n| n.len() == 4)?;
    let rx = base.starts_with("RX");
    let n: f64 = number.parse().ok()?;
    let (generation, tier) = if rx { ((n / 1000.0).floor(), (n % 1000.0 / 10.0).floor() / 10.0) } else { ((n / 100.0).floor() / 10.0, n % 100.0 / 10.0) };
    let yes = |b: bool| f64::from(u8::from(b));
    let f = [1.0, yes(rx), generation * yes(!rx), generation * yes(rx), tier * yes(!rx), tier * yes(rx), yes(base.contains(" Ti")),
        yes(base.contains("Super")), yes(base.contains(" XT")), yes(base.contains("XTX"))];
    let log: f64 = f.iter().zip(MODEL.name_coefficients).map(|(a, b)| a * b).sum();
    Some(log.exp() * if laptop { MODEL.laptop } else { 1.0 } / MODEL.reference_speed)
}

/// FPS on `gpu` times this is the FPS on an RTX 5070 Ti.
pub fn factor(gpu: &str, console: Console) -> f64 {
    let name = short_name(gpu);
    if let Some(c) = MODEL.cards.get(&name) {
        return if console == Console::S { c.s } else { c.x };
    }
    // A name that says nothing counts as a mid-range card.
    let x = speed_by_name(&name).unwrap_or(1.0 / MODEL.reference_speed).ln();
    let line = &MODEL.line[if console == Console::S { "s" } else { "x" }];
    let p = &line.points;
    let (first, last) = (p[0], p[p.len() - 1]);
    let log = if x <= first.0 {
        first.1 + line.below * (x - first.0)
    } else if x >= last.0 {
        last.1 + line.above * (x - last.0)
    } else {
        let i = p.iter().position(|q| q.0 >= x).expect("x is below the last point");
        let (a, b) = (p[i - 1], p[i]);
        a.1 + (b.1 - a.1) * (x - a.0) / (b.0 - a.0)
    };
    (-log).exp()
}

/// A build on one console, on an RTX 5070 Ti.
#[derive(Clone, Serialize, Debug)]
pub struct OnConsole {
    pub console: &'static str,
    #[serde(flatten)]
    pub fps: Fps,
    /// Worked out from the other console: no usable run of its own.
    pub estimated: bool,
    /// The cards its runs were made on, and the newest run's version.
    pub gpus: Vec<String>,
    pub version: Option<String>,
}

/// Keeps the usable runs of `consoleRuns`: a known console, a card and three FPS numbers in order.
pub fn clean(v: &Value) -> Option<String> {
    let runs: Vec<Value> = v.as_array()?.iter().filter_map(|r| {
        let console = r["console"].as_str().filter(|c| matches!(*c, "series-s" | "series-x"))?;
        let gpu = r["gpu"].as_str().map(str::trim).filter(|g| !g.is_empty())?;
        let fps: Fps = serde_json::from_value(r.clone()).ok()?;
        let ok = fps.avg > 0.0 && fps.avg <= 1000.0 && fps.median > 0.0 && fps.low1 >= 0.0 && fps.low1 <= fps.avg;
        ok.then(|| json!({ "console": console, "gpu": gpu, "avg": fps.avg, "median": fps.median, "low1": fps.low1, "version": r["version"].as_str() }))
    }).collect();
    (!runs.is_empty()).then(|| Value::from(runs).to_string())
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    let m = v.len() / 2;
    if v.len() % 2 == 1 { v[m] } else { (v[m - 1] + v[m]) / 2.0 }
}

fn both(s: Option<OnConsole>, x: Option<OnConsole>) -> Option<[OnConsole; 2]> {
    let other = |from: &OnConsole, console, f: fn(f64, f64) -> f64| OnConsole { console, fps: from.fps.map(MODEL.series_x_of_s, f), estimated: true, gpus: vec![], version: None };
    let x = x.or_else(|| Some(other(s.as_ref()?, "series-x", |a, k| a * k)))?;
    let s = s.unwrap_or_else(|| other(&x, "series-s", |a, k| a / k));
    Some([s, x])
}

/// Series S and Series X from stored runs (see [`clean`]): each run converted, then the median of each number.
pub fn consoles(runs: &str) -> Option<[OnConsole; 2]> {
    let runs: Vec<Value> = serde_json::from_str(runs).ok()?;
    let on = |console: Console, key: &'static str| {
        let of: Vec<(&Value, Fps)> = runs.iter().filter(|r| r["console"] == key)
            .filter_map(|r| Some((r, serde_json::from_value::<Fps>(r.clone()).ok()?.times(factor(r["gpu"].as_str()?, console))))).collect();
        let mut gpus: Vec<String> = of.iter().filter_map(|(r, _)| r["gpu"].as_str()).map(short_name).collect();
        gpus.sort();
        gpus.dedup();
        (!of.is_empty()).then(|| OnConsole {
            console: key,
            fps: Fps { avg: median(of.iter().map(|r| r.1.avg).collect()), median: median(of.iter().map(|r| r.1.median).collect()), low1: median(of.iter().map(|r| r.1.low1).collect()) },
            estimated: false,
            gpus,
            version: of.last().and_then(|(r, _)| r["version"].as_str()).map(String::from),
        })
    };
    both(on(Console::S, "series-s"), on(Console::X, "series-x"))
}

/// Both consoles worked out from nothing but an average on the RTX 5050 Laptop, as typed in an update without runs.
pub fn from_average(fps: f64) -> [OnConsole; 2] {
    let fps = Fps { avg: fps, median: fps, low1: fps * MODEL.low1_of_avg }.times(factor("RTX 5050 Laptop", Console::S));
    both(Some(OnConsole { console: "series-s", fps, estimated: true, gpus: vec![], version: None }), None).expect("Series S is given")
}

/// The card every number is converted to.
pub fn reference() -> &'static str {
    &MODEL.reference
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Against the numbers of the fit itself, unknown cards included.
    #[test]
    fn converts_any_card() {
        for (gpu, name, s, x) in [
            ("NVIDIA GeForce RTX 5070 Ti", "RTX 5070 Ti", 1.0000, 1.0000),
            ("AMD Radeon RX 6950 XT", "RX 6950 XT", 1.2346, 1.3432),
            ("NVIDIA GeForce RTX 5060 Ti 16GB", "RTX 5060 Ti", 1.3880, 1.4801),
            ("NVIDIA RTX 5050 Laptop 8 GB", "RTX 5050 Laptop", 2.5292, 3.1747),
            ("RTX 4070 Laptop GPU", "RTX 4070 Laptop", 2.1749, 2.1481),
            ("NVIDIA GeForce RTX 6070 Ti", "RTX 6070 Ti", 0.9944, 0.9286),
            ("AMD Radeon RX 9060 XT", "RX 9060 XT", 1.7928, 1.8301),
            ("Radeon RX 6700M", "RX 6700M", 2.3956, 2.7585),
            ("AMD Radeon RX 7900 XTX", "RX 7900 XTX", 1.0000, 1.0000),
            ("GeForce RTX 3080 Ti", "RTX 3080 Ti", 1.2309, 1.3250),
            ("AMD Radeon AI PRO R9700", "R9700", 1.0543, 1.0729),
            ("Intel(R) Arc(TM) B580 Graphics", "Arc B580", 1.8620, 1.8885),
            ("GeForce GTX 1660 Super", "GTX 1660 Super", 2.8306, 3.6037),
            ("RTX 4070 Super", "RTX 4070 Super", 1.2303, 1.3219),
            ("AMD Radeon RX 7600M XT", "RX 7600M", 2.8954, 3.6968),
            ("Some Unknown GPU", "Some Unknown GPU", 1.3880, 1.4801),
            ("AMD Radeon 890M Graphics", "890M", 4.6957, 7.1339),
            ("RX 9070 GRE", "RX 9070 GRE", 1.4798, 1.5609),
            ("NVIDIA GeForce RTX 4060 Ti", "RTX 4060 Ti", 1.9022, 1.9223),
            ("AMD Radeon RX 9070 XT (RADV GFX1201)", "RX 9070 XT", 1.0543, 1.0729),
            ("NVIDIA GeForce RTX 5080 SUPER", "RTX 5080 Super", 0.9924, 0.9040),
        ] {
            assert_eq!(short_name(gpu), name);
            assert!((factor(gpu, Console::S) - s).abs() < 0.0006, "{gpu} S {}", factor(gpu, Console::S));
            assert!((factor(gpu, Console::X) - x).abs() < 0.0006, "{gpu} X {}", factor(gpu, Console::X));
        }
        assert_eq!(short_name("RTX5070Ti"), "RTX 5070 Ti");
        assert_eq!(short_name(reference()), reference());
    }

    #[test]
    fn a_console_without_a_run_is_worked_out() {
        let runs = clean(&json!([
            { "console": "series-s", "gpu": "NVIDIA GeForce RTX 5070 Ti", "avg": 60.0, "median": 61.0, "low1": 30.0, "version": "v1" },
            { "console": "series-s", "gpu": "RTX 5070 Ti", "avg": 50.0, "median": 51.0, "low1": 20.0, "version": "v1" },
            { "console": "series-z", "gpu": "RTX 5070 Ti", "avg": 50.0, "median": 51.0, "low1": 20.0 },
            { "console": "series-x", "gpu": "RTX 5070 Ti", "avg": 50.0, "median": 51.0, "low1": 60.0 },
            { "console": "series-x", "gpu": "RTX 5070 Ti", "avg": 50.0 }
        ])).unwrap();
        let [s, x] = consoles(&runs).unwrap();
        assert_eq!((s.fps.avg, s.fps.low1, s.estimated, x.estimated), (55.0, 25.0, false, true));
        assert!(x.fps.avg > 30.0 && x.fps.avg < 40.0 && s.gpus == ["RTX 5070 Ti"]);
        assert_eq!(clean(&json!([])), None);
    }

    #[test]
    fn nothing_extra_above_30_fps() {
        assert_eq!(Fps { avg: 90.0, median: 90.0, low1: 30.0 }.speed(), 100.0);
        assert!((Fps { avg: 30.0, median: 30.0, low1: 15.0 }.speed() - 77.5).abs() < 1e-9);
    }
}
