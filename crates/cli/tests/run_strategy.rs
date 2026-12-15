//! R-765 (D-126, D-140, D-322): `trader run` decides with the strategy `strategy.id` names, and
//! `running_strategy` in `strategies.rs` is the one place that builds it.
//! Digest items: `registry::build`, `StoredAgent`, `tool_context`, `Store::calendar`,
//! `Store::put_sessions`, `Store::put_proposal`.

mod common;

use chrono::{NaiveDate, Utc};
use common::live::{d, env, run, sessions, Env};
use common::stderr;
use pt_agent::agent_id::{agent_id, AgentSpec};
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::prompt::SYSTEM_PROMPT;
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_store::trading::Mode;
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::path::Path;

const BH: &str = "bh-volscaled-v1";
const ALLOCATION: &str = r#"{"allocation":{"bh-volscaled-v1":"1"},"cash":"0"}"#;

fn signal_date() -> NaiveDate {
    d(2, 29)
}

fn set_id(e: &Env, id: &str) {
    let text = std::fs::read_to_string(&e.cfg).unwrap();
    let text = text.replacen("[strategy]\n", &format!("[strategy]\nid = \"{id}\"\n"), 1);
    std::fs::write(&e.cfg, text).unwrap();
}

/// Stage `dry_run` and, when `agent` is set, an enabled agent over `bh-volscaled-v1`.
/// Returns the agent ID, which `strategy.id` is not yet set to.
fn dry_run_env(agent: bool) -> (Env, String) {
    let e = env();
    std::fs::write(
        &e.owner,
        "stage = \"dry_run\"\nstrategy_allowlist = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n",
    )
    .unwrap();
    let weights = "a".repeat(64);
    if agent {
        let mut text = std::fs::read_to_string(&e.cfg).unwrap();
        text.push_str(&format!(
            "\n[agent]\nenabled = true\ntools = [\"bh-volscaled-v1\"]\n\n[model]\n\
             endpoint = \"http://127.0.0.1:9\"\nname = \"m\"\nweights_sha256 = \"{weights}\"\n\
             training_cutoff = \"2024-01-31\"\ntemperature = 0\nseeds = [1]\nmax_tokens = 1024\n"
        ));
        std::fs::write(&e.cfg, text).unwrap();
    }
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

fn store_path(e: &Env) -> std::path::PathBuf {
    e.dir.path().join("test.sqlite")
}

fn put_proposal(db: &Path, id: &str) {
    let store = Store::open(db).unwrap();
    let stored = store
        .put_proposal(&NewProposal {
            agent_id: id,
            session: signal_date(),
            seed: 1,
            bundle_sha256: &"b".repeat(64),
            status: "valid",
            reason: None,
            allocation_json: Some(ALLOCATION),
            allocatable_json: r#"["bh-volscaled-v1"]"#,
            created_at: Utc::now(),
        })
        .unwrap();
    assert!(stored);
}

/// The weights and orders of the dry-run decision of `id` for the signal date.
fn decision(e: &Env, id: &str) -> (BTreeMap<String, String>, usize) {
    let store = Store::open(&store_path(e)).unwrap();
    let row = store
        .decision_for(id, signal_date(), Mode::DryRun)
        .unwrap()
        .unwrap_or_else(|| panic!("no dry-run decision for {id}"));
    assert_eq!(row.strategy_id, id);
    let out: serde_json::Value = serde_json::from_str(&row.outputs_json).unwrap();
    let weights = serde_json::from_value(out["weights"].clone()).unwrap();
    (weights, out["orders"].as_array().unwrap().len())
}

fn ok(e: &Env) {
    let out = run(e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
}

fn weight(weights: &BTreeMap<String, String>, symbol: &str) -> f64 {
    weights[symbol].parse().unwrap()
}

#[test]
fn run_with_a_registry_id_decides_with_that_strategy_on_a_store_without_a_calendar() {
    // R-765 case 1: strategy.id = "bh-volscaled-v1", no stored session at the start.
    let (e, _) = dry_run_env(false);
    set_id(&e, BH);
    assert!(!store_path(&e).exists());
    ok(&e);
    let (weights, orders) = decision(&e, BH);
    assert_eq!(weights.keys().collect::<Vec<_>>(), ["SPY", "TLT"]);
    assert!(weight(&weights, "SPY") > 0.0, "{weights:?}");
    assert!(weight(&weights, "TLT") > 0.0, "{weights:?}");
    assert!(orders > 0);
}

#[test]
fn run_with_the_agent_id_and_a_full_proposal_decides_with_the_same_weights() {
    // R-765 case 2: a stored valid primary proposal of 100% bh-volscaled-v1, no session stored.
    let (plain, _) = dry_run_env(false);
    set_id(&plain, BH);
    ok(&plain);
    let (want, _) = decision(&plain, BH);

    let (e, id) = dry_run_env(true);
    set_id(&e, &id);
    put_proposal(&store_path(&e), &id);
    ok(&e);
    let (got, orders) = decision(&e, &id);
    assert_eq!(got, want);
    assert!(orders > 0);
}

#[test]
fn run_with_the_agent_id_and_no_proposal_decides_zero_weights_and_no_order() {
    // R-765 case 3: no stored proposal.
    let (e, id) = dry_run_env(true);
    set_id(&e, &id);
    ok(&e);
    let (weights, orders) = decision(&e, &id);
    // Revision 22 A11: one entry per universe symbol with a signal, each "0.000000".
    assert_eq!(weights.keys().collect::<Vec<_>>(), ["SPY", "TLT"]);
    assert!(weights.values().all(|w| w == "0.000000"), "{weights:?}");
    assert_eq!(orders, 0);
}

#[test]
fn run_reads_the_stored_calendar_at_each_call_not_when_the_command_starts() {
    // R-765 (revision 19): only the sessions before 2024-02-01 are stored at the start; the
    // venue serves the calendar through the due month-end. Both IDs give their earlier weights.
    let (plain, _) = dry_run_env(false);
    set_id(&plain, BH);
    ok(&plain);
    let (want, _) = decision(&plain, BH);

    let early: Vec<NaiveDate> = sessions().into_iter().filter(|s| *s < d(2, 1)).collect();
    assert!(!early.is_empty());

    let (e, _) = dry_run_env(false);
    set_id(&e, BH);
    Store::open(&store_path(&e))
        .unwrap()
        .put_sessions(&early)
        .unwrap();
    ok(&e);
    assert_eq!(decision(&e, BH).0, want);

    let (a, id) = dry_run_env(true);
    set_id(&a, &id);
    Store::open(&store_path(&a))
        .unwrap()
        .put_sessions(&early)
        .unwrap();
    put_proposal(&store_path(&a), &id);
    ok(&a);
    assert_eq!(decision(&a, &id).0, want);
}

/// Every `.rs` file under `dir`, recursively, sorted by path.
fn rust_files(dir: &Path) -> Vec<std::path::PathBuf> {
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
fn only_strategies_rs_builds_a_strategy_and_every_command_asks_it_for_running_strategy() {
    // R-765: the scan of crates/cli/src. Needles are built in pieces.
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let build = ["registry", "::build"].concat();
    let agent = ["StoredAgent", "::new"].concat();
    let one = ["running", "_strategy"].concat();
    let text = |name: &str| std::fs::read_to_string(src.join(name)).unwrap();
    let strategies = text("strategies.rs");
    assert!(strategies.contains(&build), "strategies.rs lacks {build}");
    assert!(strategies.contains(&agent), "strategies.rs lacks {agent}");
    assert!(strategies.contains(&format!("fn {one}")));
    let files = rust_files(&src);
    assert!(files.len() > 1, "{files:?}");
    for path in files {
        if path == src.join("strategies.rs") {
            continue;
        }
        let t = std::fs::read_to_string(&path).unwrap();
        let name = path.display();
        assert!(!t.contains(&build), "{name} contains {build}");
        assert!(!t.contains(&agent), "{name} contains {agent}");
    }
    for name in ["cmd_run.rs", "cmd_kill.rs", "cmd_ops.rs", "reporting.rs"] {
        assert!(text(name).contains(&one), "{name} does not call {one}");
    }
}
