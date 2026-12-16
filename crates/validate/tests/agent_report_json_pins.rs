//! The agent report JSON: its keys, JSON types and `signoff` object (R-1065, Revision 25 A7, A8,
//! D-365, D-166, Arch 6.12). Test-only pins of behaviour already built.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::agent::{agent_config, seeded_store, AGENT};
use common::date;
use pt_config::config::Config;
use pt_store::db::Store;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report};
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

// R-1065 (3): the validity floats are compared within 1e-12, the rounding of a decimal read as f64
// (ST-28).
const TOL: f64 = 1e-12;

const TOP_KEYS: [&str; 23] = [
    "agent_id",
    "backfilled_records",
    "bundle_mismatches",
    "completion_tokens",
    "errors",
    "first_session",
    "invalid",
    "invalid_fraction",
    "latency_ms_max",
    "latency_ms_total",
    "model_calls",
    "model_name",
    "prompt_tokens",
    "proposals",
    "scored_sessions",
    "seed_l1_mean",
    "seed_missing",
    "sharpe",
    "signoff",
    "training_cutoff",
    "vs_benchmark",
    "vs_static_blend",
    "weights_sha256",
];

fn config(min_sessions: u32, max_invalid: Decimal) -> Config {
    let mut cfg = agent_config("2024-01-31");
    cfg.agent.signoff_min_sessions = min_sessions;
    cfg.agent.signoff_max_invalid_fraction = max_invalid;
    cfg
}

/// The text of `agent-report.json` written for `evaluate_agent` of the fixture under `cfg`.
fn report_text(store: &Store, cfg: &Config, name: &str) -> String {
    let eval = evaluate_agent(store, cfg, AGENT).expect("evaluation");
    let dir = Dir::new(name);
    let path = write_agent_report(store, cfg, &eval, dir.path()).expect("report written");
    fs::read_to_string(path).expect("report file")
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).expect("report JSON")
}

/// The base eval: `config(9, 0.05)`.
fn base(name: &str) -> (String, Value) {
    let st = seeded_store();
    let text = report_text(&st, &config(9, Decimal::new(5, 2)), name);
    let value = parse(&text);
    (text, value)
}

/// The sorted keys of a JSON object.
fn keys(v: &Value) -> Vec<&str> {
    v.as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect()
}

fn assert_number(value: &Value, expected: f64, what: &str) {
    let actual = value.as_f64().expect("a float");
    assert!(
        (actual - expected).abs() <= TOL,
        "{what}: {actual} is not within {TOL} of {expected}"
    );
}

// R-1065 (1): the text is the pretty form of its own value, with no line feed after the object.
#[test]
fn the_text_is_the_pretty_form_of_the_value_it_parses_to() {
    let (text, value) = base("pins-pretty");
    assert_eq!(text, serde_json::to_string_pretty(&value).expect("pretty"));
    assert!(!text.ends_with('\n'), "no line feed after the object");
}

// R-1065 (1): the 23 top-level keys, in the order of the text.
#[test]
fn the_top_level_keys_are_the_23_names_in_byte_order() {
    let (text, value) = base("pins-keys");
    assert_eq!(keys(&value), TOP_KEYS);
    // A top-level key is a line indented by two spaces.
    let in_text: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("  \"") && !l.starts_with("   "))
        .map(|l| l.trim_start().split('"').nth(1).expect("a key"))
        .collect();
    assert_eq!(in_text, TOP_KEYS);
}

// R-1065 (2): the counts are JSON integers.
#[test]
fn the_counts_are_json_integers() {
    let (_, v) = base("pins-ints");
    let ints = [
        "scored_sessions",
        "proposals",
        "invalid",
        "errors",
        "bundle_mismatches",
        "backfilled_records",
        "seed_missing",
        "prompt_tokens",
        "completion_tokens",
        "latency_ms_total",
        "latency_ms_max",
        "model_calls",
    ];
    for name in ints {
        assert!(v[name].is_u64(), "{name} is an integer: {}", v[name]);
    }
    assert_eq!(v["scored_sessions"], json!(9));
    assert_eq!(v["proposals"], json!(9));
    assert_eq!(v["invalid"], json!(0));
    assert_eq!(v["errors"], json!(0));
}

// R-1065 (2): floats, null, the regression object and the text values.
#[test]
fn the_statistics_and_texts_have_their_json_types() {
    let (_, v) = base("pins-types");
    assert!(v["invalid_fraction"].is_f64(), "{}", v["invalid_fraction"]);
    assert_number(&v["invalid_fraction"], 0.0, "invalid_fraction");
    assert!(v["sharpe"].is_f64(), "{}", v["sharpe"]);
    assert!(v["seed_l1_mean"].is_null());
    let reg = &v["vs_benchmark"];
    assert_eq!(keys(reg), ["alpha", "alpha_t", "beta", "n"]);
    assert_eq!(reg["n"], json!(9));
    assert!(reg["n"].is_u64());
    for name in ["alpha", "alpha_t", "beta"] {
        assert!(reg[name].is_f64(), "{name}: {}", reg[name]);
    }
    assert_eq!(v["first_session"], json!("2024-02-26"));
    assert_eq!(v["training_cutoff"], json!("2024-01-31"));
}

// R-1065 (3): the signoff object, each criterion with its value and limit.
#[test]
fn the_signoff_object_holds_three_criteria_and_a_passing_verdict() {
    let (_, v) = base("pins-signoff");
    let s = &v["signoff"];
    assert_eq!(keys(s), ["fidelity", "sessions", "validity", "verdict"]);
    for name in ["fidelity", "sessions", "validity"] {
        assert_eq!(keys(&s[name]), ["limit", "pass", "value"], "{name}");
        assert_eq!(s[name]["pass"], json!(true), "{name}.pass");
    }
    assert_eq!(s["sessions"]["value"], json!(9));
    assert_eq!(s["sessions"]["limit"], json!(9));
    assert!(s["sessions"]["value"].is_u64() && s["sessions"]["limit"].is_u64());
    assert_eq!(s["fidelity"]["value"], json!(0));
    assert_eq!(s["fidelity"]["limit"], json!(0));
    assert!(s["fidelity"]["value"].is_u64() && s["fidelity"]["limit"].is_u64());
    assert!(s["validity"]["value"].is_f64() && s["validity"]["limit"].is_f64());
    assert_number(&s["validity"]["value"], 0.0, "validity.value");
    assert_number(&s["validity"]["limit"], 0.05, "validity.limit");
    assert_eq!(s["verdict"], json!("pass"));
}

// R-1065 (3): one session short of the minimum fails `sessions` and the verdict.
#[test]
fn a_minimum_of_ten_fails_the_sessions_criterion_and_the_verdict() {
    let st = seeded_store();
    let v = parse(&report_text(
        &st,
        &config(10, Decimal::new(5, 2)),
        "pins-ten",
    ));
    let s = &v["signoff"];
    assert_eq!(s["sessions"]["pass"], json!(false));
    assert_eq!(s["sessions"]["value"], json!(9));
    assert_eq!(s["sessions"]["limit"], json!(10));
    assert_eq!(s["fidelity"]["pass"], json!(true));
    assert_eq!(s["validity"]["pass"], json!(true));
    assert_eq!(s["verdict"], json!("fail"));
}

// R-1065 (4): an unset training cutoff is written as null.
#[test]
fn an_unset_training_cutoff_is_null() {
    let st = seeded_store();
    let mut cfg = config(9, Decimal::new(5, 2));
    cfg.model.training_cutoff = None;
    let v = parse(&report_text(&st, &cfg, "pins-nocutoff"));
    assert!(v["training_cutoff"].is_null(), "{}", v["training_cutoff"]);
    assert_eq!(keys(&v), TOP_KEYS);
}

// R-1065 (5): with no scored session the statistics are null and the verdict is fail.
#[test]
fn no_scored_session_writes_null_statistics_and_a_failing_verdict() {
    let st = seeded_store();
    let mut cfg = config(9, Decimal::new(5, 2));
    cfg.model.training_cutoff = Some(date(2024, 3, 8));
    let v = parse(&report_text(&st, &cfg, "pins-none"));
    assert_eq!(v["scored_sessions"], json!(0));
    for name in ["sharpe", "vs_benchmark", "vs_static_blend", "seed_l1_mean"] {
        assert!(v[name].is_null(), "{name}: {}", v[name]);
    }
    assert_eq!(v["training_cutoff"], json!("2024-03-08"));
    assert_eq!(v["signoff"]["sessions"]["pass"], json!(false));
    assert_eq!(v["signoff"]["verdict"], json!("fail"));
}
