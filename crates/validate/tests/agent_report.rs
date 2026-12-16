//! The agent report JSON (R-853, D-166, S154-X11, Arch 6.12).

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::agent::{agent_config, put, put_range, seeded_store, AGENT, PRIMARY_SEED};
use common::{date, store};
use pt_config::config::Config;
use pt_store::db::Store;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report, AgentEval, Regression};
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

/// The names of the entries of `dir` that end in `.tmp`.
fn temporary_entries(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect()
}

// R-853: the JSON path is returned, the plain fields are those of the evaluation and the
// config, and the ten statistics are written under the field names of `AgentEval`.
#[test]
fn the_base_rows_write_the_json_with_the_identity_and_counts() {
    let st = seeded_store();
    let cfg = config(9, Decimal::new(5, 2));
    let eval = base_eval(&st, &cfg);
    let dir = Dir::new("base");
    let path = write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    assert_eq!(path, dir.path().join("agent-report.json"));
    let json = read_json(&path);
    assert_eq!(json["agent_id"], json!(AGENT));
    assert_eq!(json["model_name"], json!("m"));
    assert_eq!(json["weights_sha256"], json!("ab".repeat(32)));
    assert_eq!(json["training_cutoff"], json!("2024-01-31"));
    assert_eq!(json["first_session"], json!("2024-02-26"));
    assert_eq!(json["scored_sessions"], json!(9));
    assert_eq!(json["proposals"], json!(9));
    assert_eq!(json["invalid"], json!(0));
    assert_eq!(json["errors"], json!(0));
    assert_number(&json["invalid_fraction"], Some(0.0), "invalid_fraction");
    assert_eq!(json["bundle_mismatches"], json!(0));
    assert_eq!(json["backfilled_records"], json!(0));
    assert_eq!(temporary_entries(dir.path()), Vec::<String>::new());
    let object = json.as_object().expect("a JSON object");
    let missing: Vec<&str> = STATISTICS
        .iter()
        .copied()
        .filter(|key| !object.contains_key(*key))
        .collect();
    assert_eq!(missing, Vec::<&str>::new());
    assert_statistics(&json, &eval);
}

/// The tolerance of a statistic read back from the JSON: serde_json writes an
/// f64 in its shortest round-trip form, so only the last bit may differ.
const VALUE_TOL: f64 = 1e-12;

/// Asserts that the optional number `value` equals `expected` within `VALUE_TOL`.
fn assert_number(value: &Value, expected: Option<f64>, what: &str) {
    match expected {
        None => assert_eq!(value, &Value::Null, "{what}"),
        Some(e) => {
            let actual = value.as_f64().expect("a number");
            assert!(
                (actual - e).abs() <= VALUE_TOL,
                "{what}: {actual} is not within {VALUE_TOL} of {e}"
            );
        }
    }
}

/// Asserts that the regression object `value` holds the fields of `expected`.
fn assert_regression(value: &Value, expected: Option<&Regression>, what: &str) {
    let Some(r) = expected else {
        assert_eq!(value, &Value::Null, "{what}");
        return;
    };
    assert_number(&value["alpha"], Some(r.alpha), &format!("{what}.alpha"));
    assert_number(&value["beta"], Some(r.beta), &format!("{what}.beta"));
    assert_number(
        &value["alpha_t"],
        Some(r.alpha_t),
        &format!("{what}.alpha_t"),
    );
    assert_eq!(value["n"], json!(r.n), "{what}.n");
}

/// Asserts that the ten statistics of the JSON are those of `eval`.
fn assert_statistics(json: &Value, eval: &AgentEval) {
    assert_number(&json["sharpe"], eval.sharpe, "sharpe");
    assert_regression(
        &json["vs_benchmark"],
        eval.vs_benchmark.as_ref(),
        "vs_benchmark",
    );
    assert_regression(
        &json["vs_static_blend"],
        eval.vs_static_blend.as_ref(),
        "vs_static_blend",
    );
    assert_number(&json["seed_l1_mean"], eval.seed_l1_mean, "seed_l1_mean");
    assert_eq!(json["seed_missing"], json!(eval.seed_missing));
    assert_eq!(json["prompt_tokens"], json!(eval.prompt_tokens));
    assert_eq!(json["completion_tokens"], json!(eval.completion_tokens));
    assert_eq!(json["latency_ms_total"], json!(eval.latency_ms_total));
    assert_eq!(json["latency_ms_max"], json!(eval.latency_ms_max));
    assert_eq!(json["model_calls"], json!(eval.model_calls));
}

// R-853: each statistic is written under its own name, so distinct values for every
// field catch a swap of two of them or a value written as null.
#[test]
fn the_statistics_are_written_with_the_values_of_the_evaluation() {
    let st = seeded_store();
    let cfg = config(9, Decimal::new(5, 2));
    let mut eval = base_eval(&st, &cfg);
    eval.sharpe = Some(0.125);
    eval.vs_benchmark = Some(Regression {
        alpha: 0.001,
        beta: 0.5,
        alpha_t: 1.5,
        n: 9,
    });
    eval.vs_static_blend = Some(Regression {
        alpha: -0.002,
        beta: 0.75,
        alpha_t: -2.5,
        n: 8,
    });
    eval.seed_l1_mean = Some(0.375);
    eval.seed_missing = 2;
    eval.prompt_tokens = 1000;
    eval.completion_tokens = 200;
    eval.latency_ms_total = 3000;
    eval.latency_ms_max = 700;
    eval.model_calls = 11;
    let json = report(&st, &cfg, &eval, "statistics");
    assert_statistics(&json, &eval);
}

/// The statistics of `AgentEval`, written under the same names.
const STATISTICS: [&str; 10] = [
    "sharpe",
    "vs_benchmark",
    "vs_static_blend",
    "seed_l1_mean",
    "seed_missing",
    "prompt_tokens",
    "completion_tokens",
    "latency_ms_total",
    "latency_ms_max",
    "model_calls",
];

// R-853 example: valid, invalid, error, none, valid on 02-26 to 03-01.
#[test]
fn invalid_fraction_counts_the_session_without_a_proposal_as_not_valid() {
    let st = store();
    put(&st, AGENT, date(2024, 2, 26), PRIMARY_SEED, "valid");
    put(&st, AGENT, date(2024, 2, 27), PRIMARY_SEED, "invalid");
    put(&st, AGENT, date(2024, 2, 28), PRIMARY_SEED, "error");
    put(&st, AGENT, date(2024, 3, 1), PRIMARY_SEED, "valid");
    let cfg = config(1, Decimal::ONE);
    let json = report(&st, &cfg, &base_eval(&st, &cfg), "fraction");
    assert_eq!(json["scored_sessions"], json!(4));
    assert_eq!(json["proposals"], json!(3));
    assert_eq!(json["invalid"], json!(1));
    assert_eq!(json["errors"], json!(1));
    assert_number(&json["invalid_fraction"], Some(0.75), "invalid_fraction");
}

// R-853: 0 when no session is scored.
#[test]
fn no_scored_session_gives_a_zero_fraction() {
    let st = seeded_store();
    let mut cfg = config(1, Decimal::ONE);
    cfg.model.training_cutoff = Some(date(2024, 3, 8));
    let eval = base_eval(&st, &cfg);
    assert_eq!(eval.scored_sessions, 0);
    let json = report(&st, &cfg, &eval, "none");
    assert_eq!(json["scored_sessions"], json!(0));
    assert_number(&json["invalid_fraction"], Some(0.0), "invalid_fraction");
}

// R-853: writing twice replaces the JSON and leaves no temporary file.
#[test]
fn writing_twice_replaces_the_json() {
    let st = seeded_store();
    let cfg = config(9, Decimal::new(5, 2));
    let mut eval = base_eval(&st, &cfg);
    let dir = Dir::new("twice");
    let first = write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    assert_eq!(read_json(&first)["bundle_mismatches"], json!(0));
    eval.bundle_mismatches = 3;
    let second = write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    assert_eq!(first, second);
    assert_eq!(read_json(&second)["bundle_mismatches"], json!(3));
    assert_eq!(temporary_entries(dir.path()), Vec::<String>::new());
}

// R-853, R-1049: a row of the second seed is no primary-seed proposal and changes no count.
#[test]
fn rows_of_the_second_seed_are_not_counted_as_proposals() {
    let st = store();
    put_range(&st, AGENT, date(2024, 2, 26), date(2024, 3, 1));
    put(&st, AGENT, date(2024, 2, 27), 2, "invalid");
    let cfg = config(1, Decimal::ONE);
    let json = report(&st, &cfg, &base_eval(&st, &cfg), "seed2");
    assert_eq!(json["proposals"], json!(4));
    assert_eq!(json["invalid"], json!(0));
    assert_number(&json["invalid_fraction"], Some(0.0), "invalid_fraction");
}
