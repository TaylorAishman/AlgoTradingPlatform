//! The sign-off criteria of the agent report JSON (R-853, D-166, S154-X11, Arch 6.12).

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::agent::{agent_config, seeded_store, AGENT};
use common::date;
use pt_config::config::Config;
use pt_store::db::Store;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report, AgentEval};
use rust_decimal::Decimal;
use serde_json::{json, Value};

/// A directory of its own under the system temporary directory, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let path = std::env::temp_dir().join(format!("pt-validate-{}-{name}", std::process::id()));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temporary directory");
        Dir(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

// An f64 of the report read back from the JSON: serde_json writes the shortest round-trip
// form, so only rounding may differ (ST-28).
const TOL: f64 = 1e-12;

fn config(min_sessions: u32, max_invalid: Decimal) -> Config {
    let mut cfg = agent_config("2024-01-31");
    cfg.agent.signoff_min_sessions = min_sessions;
    cfg.agent.signoff_max_invalid_fraction = max_invalid;
    cfg
}

fn read_json(path: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(path).expect("report file")).expect("report JSON")
}

/// The report of `eval`, written to a fresh directory named `name`.
fn report(store: &Store, cfg: &Config, eval: &AgentEval, name: &str) -> Value {
    let dir = Dir::new(name);
    let path = write_agent_report(store, cfg, eval, dir.path()).expect("report written");
    read_json(&path)
}

fn base_eval(store: &Store, cfg: &Config) -> AgentEval {
    evaluate_agent(store, cfg, AGENT).expect("evaluation")
}

/// The three criteria and the verdict of a report.
fn signoff(json: &Value) -> [Value; 4] {
    let s = &json["signoff"];
    [
        s["sessions"].clone(),
        s["fidelity"].clone(),
        s["validity"].clone(),
        s["verdict"].clone(),
    ]
}

/// Asserts that the f64 `value` of the JSON is a number within `TOL` of `expected`.
fn assert_number(value: &Value, expected: f64, what: &str) {
    let actual = value.as_f64().expect("a number");
    assert!(
        (actual - expected).abs() <= TOL,
        "{what}: {actual} is not within {TOL} of {expected}"
    );
}

/// Asserts that two `validity` criteria hold the same `pass`, and `value` and `limit` within `TOL`.
fn assert_same_validity(got: &Value, want: &Value) {
    assert_eq!(got["pass"], want["pass"], "validity.pass");
    assert!(want["pass"].is_boolean(), "validity.pass is a bool: {want}");
    let value = want["value"].as_f64().expect("a number");
    assert_number(&got["value"], value, "validity.value");
    let limit = want["limit"].as_f64().expect("a number");
    assert_number(&got["limit"], limit, "validity.limit");
}

fn assert_passes(json: &Value) {
    assert_eq!(json["signoff"]["verdict"], json!("pass"));
}

fn assert_not_pass(json: &Value) {
    let verdict = &json["signoff"]["verdict"];
    assert!(!verdict.is_null(), "a verdict is written");
    assert_ne!(verdict, &json!("pass"));
}

// R-853: the base rows meet the three criteria, so each is written as passing.
#[test]
fn the_base_rows_pass() {
    let st = seeded_store();
    let cfg = config(9, Decimal::new(5, 2));
    let json = report(&st, &cfg, &base_eval(&st, &cfg), "base");
    assert_passes(&json);
    for name in ["sessions", "fidelity", "validity"] {
        assert_eq!(json["signoff"][name]["pass"], json!(true), "{name}");
    }
}

// R-853: with no session scored the sessions criterion cannot hold (minimum >= 1).
#[test]
fn no_scored_session_does_not_pass() {
    let st = seeded_store();
    let mut cfg = config(1, Decimal::ONE);
    cfg.model.training_cutoff = Some(date(2024, 3, 8));
    let eval = base_eval(&st, &cfg);
    assert_eq!(eval.scored_sessions, 0);
    let json = report(&st, &cfg, &eval, "none");
    assert_eq!(json["scored_sessions"], json!(0));
    assert_number(&json["invalid_fraction"], 0.0, "invalid_fraction");
    assert_not_pass(&json);
}

// R-853: `sessions` is `scored_sessions >= minimum`, equality included.
#[test]
fn the_sessions_criterion_holds_at_the_minimum_and_fails_one_below_it() {
    let st = seeded_store();
    let at = config(9, Decimal::new(5, 2));
    let below = config(10, Decimal::new(5, 2));
    let pass = report(&st, &at, &base_eval(&st, &at), "sess-at");
    let fail = report(&st, &below, &base_eval(&st, &below), "sess-below");
    assert_passes(&pass);
    assert_not_pass(&fail);
    let [s0, f0, v0, _] = signoff(&pass);
    let [s1, f1, v1, _] = signoff(&fail);
    assert_ne!(s0, s1);
    assert_eq!(f0, f1);
    assert_same_validity(&v0, &v1);
}

// R-853: `validity` is `invalid_fraction <= maximum`, equality included (0.75 of the example).
#[test]
fn the_validity_criterion_holds_at_the_maximum_and_fails_above_it() {
    let st = seeded_store();
    let cfg = config(4, Decimal::new(75, 2));
    let mut eval = base_eval(&st, &cfg);
    eval.scored_sessions = 4;
    eval.proposals = 3;
    eval.invalid = 1;
    eval.errors = 1;
    let pass = report(&st, &cfg, &eval, "valid-at");
    let strict = config(4, Decimal::new(7499, 4));
    let fail = report(&st, &strict, &eval, "valid-above");
    assert_passes(&pass);
    assert_not_pass(&fail);
    let [s0, f0, v0, _] = signoff(&pass);
    let [s1, f1, v1, _] = signoff(&fail);
    assert_ne!(v0["pass"], v1["pass"]);
    assert_eq!((s0, f0), (s1, f1));
}

// R-853: `fidelity` is `bundle_mismatches == 0`; the count is written as given.
#[test]
fn one_bundle_mismatch_fails_fidelity_only() {
    let st = seeded_store();
    let cfg = config(9, Decimal::new(5, 2));
    let mut eval = base_eval(&st, &cfg);
    let pass = report(&st, &cfg, &eval, "fid-0");
    eval.bundle_mismatches = 1;
    eval.backfilled_records = 7;
    let fail = report(&st, &cfg, &eval, "fid-1");
    assert_eq!(fail["bundle_mismatches"], json!(1));
    assert_eq!(fail["backfilled_records"], json!(7));
    assert_not_pass(&fail);
    let [s0, f0, v0, _] = signoff(&pass);
    let [s1, f1, v1, _] = signoff(&fail);
    assert_ne!(f0, f1);
    assert_eq!(s0, s1);
    assert_same_validity(&v0, &v1);
}

// R-853: no criterion reads a return, so a losing agent with the other criteria met passes.
#[test]
fn a_losing_agent_that_meets_the_three_criteria_passes() {
    let st = seeded_store();
    let cfg = config(9, Decimal::new(5, 2));
    let mut eval = base_eval(&st, &cfg);
    eval.sharpe = Some(-5.0);
    eval.vs_benchmark = None;
    eval.vs_static_blend = None;
    assert_passes(&report(&st, &cfg, &eval, "losing"));
}
