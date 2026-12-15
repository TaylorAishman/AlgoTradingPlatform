//! R-1047 (D-350, D-349, D-126): `trader run` with the agent ID scales each weight of the
//! decision by 1 minus the cash fraction of the stored allocation; a registry ID is not scaled.
//! Digest items: `StoredAgent::exposure`, `Strategy::exposure`, `agent_id`,
//! `Store::put_proposal`, `Store::decision_for`.

mod common;

use chrono::{NaiveDate, Utc};
use common::live::{d, env, run, Env};
use common::stderr;
use pt_agent::agent_id::{agent_id, AgentSpec};
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::prompt::SYSTEM_PROMPT;
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_store::trading::Mode;
use rust_decimal::{Decimal, RoundingStrategy};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

const BH: &str = "bh-volscaled-v1";
const FULL: &str = r#"{"allocation":{"bh-volscaled-v1":"1"},"cash":"0"}"#;
const HALF: &str = r#"{"allocation":{"bh-volscaled-v1":"0.5"},"cash":"0.5"}"#;
const QUARTER: &str = r#"{"allocation":{"bh-volscaled-v1":"0.25"},"cash":"0.75"}"#;
const ALL_CASH: &str = r#"{"allocation":{},"cash":"1"}"#;

struct Decided {
    strategy_id: String,
    weights: BTreeMap<String, String>,
    target: BTreeMap<String, Decimal>,
    orders: usize,
}

fn signal_date() -> NaiveDate {
    d(2, 29)
}

fn set_id(e: &Env, id: &str) {
    let text = std::fs::read_to_string(&e.cfg).unwrap();
    let text = text.replacen("[strategy]\n", &format!("[strategy]\nid = \"{id}\"\n"), 1);
    std::fs::write(&e.cfg, text).unwrap();
}

/// A `dry_run` environment with the agent over `bh-volscaled-v1`; returns the agent ID.
fn agent_env() -> (Env, String) {
    let e = env();
    std::fs::write(
        &e.owner,
        "stage = \"dry_run\"\nstrategy_allowlist = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n",
    )
    .unwrap();
    let weights = "a".repeat(64);
    let mut text = std::fs::read_to_string(&e.cfg).unwrap();
    text.push_str(&format!(
        "\n[agent]\nenabled = true\ntools = [\"bh-volscaled-v1\"]\n\n[model]\n\
         endpoint = \"http://127.0.0.1:9\"\nname = \"m\"\nweights_sha256 = \"{weights}\"\n\
         training_cutoff = \"2024-01-31\"\ntemperature = 0\nseeds = [1]\nmax_tokens = 1024\n"
    ));
    std::fs::write(&e.cfg, text).unwrap();
    let tools = [BH.to_string()];
    let id = agent_id(&AgentSpec {
        model_name: "m",
        weights_sha256: &weights,
        prompt_sha256: &sha256_hex(SYSTEM_PROMPT),
        bundle_version: BUNDLE_VERSION,
        tools: &tools,
        temperature: Decimal::ZERO,
        seeds: &[1],
        max_tokens: 1024,
        max_tool_calls: 8,
    });
    (e, id)
}

/// Stores one valid proposal of seed 1 for `agent` and runs the command with `strategy.id = use_id`
/// (the agent ID when `None`). Returns the dry-run decision of `use_id`.
fn decide(allocation: &str, use_id: Option<&str>) -> Decided {
    let (e, agent) = agent_env();
    let id = use_id.unwrap_or(&agent).to_string();
    set_id(&e, &id);
    let db = e.dir.path().join("test.sqlite");
    let store = Store::open(&db).unwrap();
    let stored = store
        .put_proposal(&NewProposal {
            agent_id: &agent,
            session: signal_date(),
            seed: 1,
            bundle_sha256: &"b".repeat(64),
            status: "valid",
            reason: None,
            allocation_json: Some(allocation),
            allocatable_json: r#"["bh-volscaled-v1"]"#,
            created_at: Utc::now(),
        })
        .unwrap();
    assert!(stored);
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let row = store
        .decision_for(&id, signal_date(), Mode::DryRun)
        .unwrap()
        .unwrap_or_else(|| panic!("no dry-run decision for {id}"));
    let v: serde_json::Value = serde_json::from_str(&row.outputs_json).unwrap();
    let target = v["target"]
        .as_object()
        .unwrap()
        .iter()
        .map(|(k, n)| (k.clone(), n.to_string().trim_matches('"').parse().unwrap()))
        .collect();
    Decided {
        strategy_id: row.strategy_id,
        weights: serde_json::from_value(v["weights"].clone()).unwrap(),
        target,
        orders: v["orders"].as_array().unwrap().len(),
    }
}

/// The text of `full` scaled by `e`: the product rounded half away from zero to six places.
fn scaled(full: &str, e: &str) -> String {
    let w: Decimal = full.parse().unwrap();
    let e: Decimal = e.parse().unwrap();
    let r = (w * e).round_dp_with_strategy(6, RoundingStrategy::MidpointAwayFromZero);
    format!("{r:.6}")
}

fn assert_scaled(full: &Decided, got: &Decided, e: &str) {
    assert_eq!(got.weights.keys().collect::<Vec<_>>(), ["SPY", "TLT"]);
    for symbol in ["SPY", "TLT"] {
        assert_eq!(
            got.weights[symbol],
            scaled(&full.weights[symbol], e),
            "{symbol}"
        );
    }
}

#[test]
fn a_cash_fraction_of_a_half_halves_the_weights_of_the_agent_decision() {
    // R-1047 case (1).
    let full = decide(FULL, None);
    let half = decide(HALF, None);
    assert_eq!(half.strategy_id, full.strategy_id);
    assert_scaled(&full, &half, "0.5");
    for symbol in ["SPY", "TLT"] {
        assert_ne!(half.weights[symbol], full.weights[symbol], "{symbol}");
        let two = half.target[symbol] * Decimal::TWO;
        assert!(
            (two - full.target[symbol]).abs() <= Decimal::TWO,
            "{symbol}"
        );
    }
    assert!(half.orders > 0);
}

#[test]
fn a_cash_fraction_of_three_quarters_scales_the_weights_by_a_quarter() {
    // R-1047 case (2).
    let full = decide(FULL, None);
    let quarter = decide(QUARTER, None);
    assert_scaled(&full, &quarter, "0.25");
    for symbol in ["SPY", "TLT"] {
        assert_ne!(quarter.weights[symbol], full.weights[symbol], "{symbol}");
    }
}

#[test]
fn a_cash_fraction_of_one_gives_zero_weights_and_no_order() {
    // R-1047 case (3): a negative case, the full-cash allocation.
    let full = decide(FULL, None);
    assert!(full.orders > 0);
    let cash = decide(ALL_CASH, None);
    assert_eq!(cash.weights.keys().collect::<Vec<_>>(), ["SPY", "TLT"]);
    assert!(
        cash.weights.values().all(|w| w == "0.000000"),
        "{:?}",
        cash.weights
    );
    assert_eq!(cash.orders, 0);
}

#[test]
fn a_registry_id_is_not_scaled_by_a_stored_cash_fraction() {
    // R-1047 case (4): strategy.id = "bh-volscaled-v1" with the proposal of (1) stored under
    // the agent ID.
    let full = decide(FULL, None);
    let registry = decide(HALF, Some(BH));
    assert_eq!(registry.strategy_id, BH);
    assert_eq!(registry.weights, full.weights);
}

/// Every `.rs` file under `dir`, recursively, sorted by path.
fn rust_files(dir: &Path) -> Vec<PathBuf> {
    let mut files = Vec::new();
    for entry in std::fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(rust_files(&path));
        } else if path.extension().is_some_and(|x| x == "rs") {
            files.push(path);
        }
    }
    files.sort();
    files
}

#[test]
fn one_file_under_cli_src_implements_strategy() {
    // R-1047 case (4): the scan finds `impl Strategy for` in strategies.rs only.
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let needle = ["impl Strategy", " for"].concat();
    let found: Vec<String> = rust_files(&src)
        .into_iter()
        .filter(|p| std::fs::read_to_string(p).unwrap().contains(&needle))
        .map(|p| p.strip_prefix(&src).unwrap().display().to_string())
        .collect();
    assert_eq!(found, ["strategies.rs"]);
}
