//! The gate rules v4 (1 Jan 2027): seven gates in five checks. `fair.integrity.v4` in builds.json says what each gate
//! gave; the cost of a failed one is worked out here, so a new verdict changes the score without touching the
//! fidelity rating.
//!
//! - Check 1, G0 provenance: a fail takes the build off the website (the `listed_builds` view). "unverified" (its
//!   source cannot be reached) keeps it listed without a rank.
//! - Check 2, G1 draws and pipelines and G2 ray-tracing geometry. Draws left out only while their pipeline compiles
//!   pass when no steady frame misses any.
//! - Check 3, G4 loops and mesh. Check 4, G3 present sync and G5 frame accounting. Check 5, G6 defaults.
//!
//! A gate that is on hold or not in the list costs nothing under v4.

use serde_json::{json, Map, Value};

pub const GATES: [&str; 7] = ["g0", "g1", "g2", "g3", "g4", "g5", "g6"];
/// The five checks and their gates.
pub const CHECKS: [(&str, &[&str]); 5] =
    [("provenance", &["g0"]), ("world", &["g1", "g2"]), ("loops", &["g4"]), ("frames", &["g3", "g5"]), ("defaults", &["g6"])];

/// Fidelity points a failed gate costs: three times what G1 to G4 cost before v4.
const WORLD: f64 = 9.0;
const LOOPS: f64 = 6.0;
/// Once for check 4, whether G3, G5 or both failed.
const FRAMES: f64 = 6.0;
/// What a failed check 5 costs at least, the default-config points already taken off included.
const DEFAULTS: f64 = 6.0;

/// Keeps what is known of `fair.integrity.v4`; None when it has no gate.
pub fn clean(v: &Value) -> Option<Value> {
    let gates: Map<String, Value> = GATES.iter().filter_map(|g| {
        let s = v["gates"][*g].as_str()?;
        (matches!(s, "pass" | "fail" | "hold") || (*g == "g0" && s == "unverified")).then(|| (g.to_string(), json!(s)))
    }).collect();
    if gates.is_empty() {
        return None;
    }
    let mut out = json!({ "gates": gates });
    if let Some(t) = v["track"].as_str().filter(|t| matches!(*t, "strict-parity" | "native-enhanced")) {
        out["track"] = json!(t);
    }
    for k in ["version", "checkedBy"] {
        if let Some(s) = v[k].as_str().map(str::trim).filter(|s| !s.is_empty()) {
            out[k] = json!(s);
        }
    }
    let notes: Vec<&str> = v["notes"].as_array().into_iter().flatten().filter_map(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).collect();
    if !notes.is_empty() {
        out["notes"] = json!(notes);
    }
    Some(out)
}

/// Whether the build keeps its rank: not when its source could not be reached for gate 0.
pub fn can_rank(fair: &Value) -> bool {
    !matches!(fair["integrity"]["v4"]["gates"]["g0"].as_str(), Some("unverified" | "fail"))
}

/// The points in a line such as "Integrity: -3 G1, ...", with its text after the number.
fn cost<'a>(line: &'a str, prefix: &str) -> Option<(f64, &'a str)> {
    let rest = line.strip_prefix(prefix)?.trim_start().strip_prefix('-')?;
    let end = rest.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(rest.len());
    Some((rest[..end].parse().ok()?, rest[end..].trim_start()))
}

/// Puts the v4 costs in `fair`: the old "Integrity:" points of every gate v4 has a verdict on make way for the v4 ones,
/// and `integrity.v4` gets its `checks` and `overall`. Returns the change in the fidelity rating.
pub fn apply(fair: &mut Value) -> f64 {
    let gates = fair["integrity"]["v4"]["gates"].clone();
    if !gates.is_object() {
        return 0.0;
    }
    let failed = |g: &str| gates[g] == "fail";
    let mut delta = 0.0;
    let mut points: Vec<String> = Vec::new();
    for line in fair["points"].as_array().into_iter().flatten().filter_map(Value::as_str) {
        if let Some((n, rest)) = cost(line, "Integrity:")
            && GATES.iter().any(|g| gates[*g].is_string() && rest.starts_with(&g.to_uppercase()))
        {
            delta += n;
            continue;
        }
        points.push(line.to_string());
    }
    let defaults: f64 = points.iter().filter_map(|l| cost(l, "Default config:")).map(|(n, _)| n).sum();
    let mut take = |n: f64, what: &str| {
        delta -= n;
        points.push(format!("Integrity v4: -{n} {what}"));
    };
    if failed("g1") { take(WORLD, "G1, draws or materials left out"); }
    if failed("g2") { take(WORLD, "G2, ray-tracing geometry can be missed"); }
    if failed("g4") { take(LOOPS, "G4, shader loops or mesh dispatches cut short"); }
    match (failed("g3"), failed("g5")) {
        (true, true) => take(FRAMES, "G3 and G5, frames shown before their work is done and counted wrongly"),
        (true, false) => take(FRAMES, "G3, frames shown before their work is done"),
        (false, true) => take(FRAMES, "G5, frames counted wrongly"),
        _ => {}
    }
    if failed("g6") && defaults < DEFAULTS {
        take(DEFAULTS - defaults, "G6, unfair defaults (they cost at least 6 in all)");
    }
    let mut checks = Map::new();
    for (name, of) in CHECKS {
        let all: Vec<Option<&str>> = of.iter().map(|g| gates[*g].as_str()).collect();
        let r = if all.contains(&Some("fail")) { "fail" }
            else if all.iter().all(|s| *s == Some("pass")) { "pass" }
            else if all.iter().any(|s| matches!(s, Some("hold" | "unverified"))) { "hold" }
            else { "open" };
        checks.insert(name.into(), json!(r));
    }
    let has = |r: &str| checks.values().any(|v| v == r);
    let overall = if has("fail") { "reject" } else if has("hold") || has("open") { "hold" } else { "pass" };
    fair["integrity"]["v4"]["checks"] = json!(checks);
    fair["integrity"]["v4"]["overall"] = json!(overall);
    if points.is_empty() {
        if let Some(f) = fair.as_object_mut() { f.remove("points"); }
    } else {
        fair["points"] = json!(points);
    }
    delta
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(gates: Value, points: &[&str]) -> (f64, Value) {
        let mut f = json!({ "points": points, "integrity": { "gates": {}, "v4": { "gates": gates } } });
        let d = apply(&mut f);
        (d, f)
    }

    #[test]
    fn every_failed_gate_costs_three_times_as_much() {
        let old = ["Integrity: -3 G1, a", "Integrity: -3 G2, b", "Integrity: -2 G3, c", "Integrity: -2 G4, d", "Fair run: -2 x"];
        let (d, f) = run(json!({ "g1": "fail", "g2": "fail", "g3": "fail", "g4": "fail" }), &old);
        assert_eq!(d, -20.0); // 30 in place of 10
        assert_eq!(f["points"].as_array().unwrap().len(), 5);
        assert_eq!(f["points"][0], json!("Fair run: -2 x"));
        assert_eq!(f["integrity"]["v4"]["overall"], json!("reject"));
    }

    #[test]
    fn check_4_costs_once_and_check_5_only_tops_up() {
        assert_eq!(run(json!({ "g3": "fail", "g5": "fail" }), &[]).0, -6.0);
        assert_eq!(run(json!({ "g5": "fail" }), &[]).0, -6.0);
        assert_eq!(run(json!({ "g6": "fail" }), &[]).0, -6.0);
        assert_eq!(run(json!({ "g6": "fail" }), &["Default config: -3 a"]).0, -3.0);
        assert_eq!(run(json!({ "g6": "fail" }), &["Default config: -10 a", "Default config: -3 b"]).0, 0.0);
    }

    #[test]
    fn a_hold_costs_nothing_and_an_unchecked_gate_keeps_its_old_points() {
        let (d, f) = run(json!({ "g1": "hold" }), &["Integrity: -3 G1, a", "Integrity: -3 G2 not checked, counted as failed"]);
        assert_eq!(d, 3.0);
        assert_eq!(f["points"], json!(["Integrity: -3 G2 not checked, counted as failed"]));
        assert_eq!(f["integrity"]["v4"]["checks"], json!({ "provenance": "open", "world": "hold", "loops": "open", "frames": "open", "defaults": "open" }));
        // Without a v4 verdict nothing changes.
        let mut plain = json!({ "points": ["Integrity: -3 G1, a"], "integrity": { "gates": { "g1": "fail" } } });
        let before = plain.clone();
        assert_eq!((apply(&mut plain), plain), (0.0, before));
        let all = run(json!({ "g0": "pass", "g1": "pass", "g2": "pass", "g3": "pass", "g4": "pass", "g5": "pass", "g6": "pass" }), &[]);
        assert_eq!((all.0, &all.1["integrity"]["v4"]["overall"]), (0.0, &json!("pass")));
    }

    #[test]
    fn keeps_only_known_gates() {
        let v = clean(&json!({ "gates": { "g0": "unverified", "g1": "unverified", "g2": "fail", "g7": "pass" }, "track": "x", "version": " v1 ", "notes": ["", "n"] }));
        assert_eq!(v, Some(json!({ "gates": { "g0": "unverified", "g2": "fail" }, "version": "v1", "notes": ["n"] })));
        assert_eq!(clean(&json!({ "gates": { "g1": "maybe" } })), None);
        assert!(!can_rank(&json!({ "integrity": { "v4": v } })) && can_rank(&Value::Null));
    }
}
