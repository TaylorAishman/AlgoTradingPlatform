//! R-764 (D-140, D-128): `run`, `report` and `signoff report` accept any registry ID and the
//! current agent ID as `strategy.id`, and refuse any other before the store is opened.
//! Digest items: `pt_strategy::registry::IDS`, `pt_agent::agent_id::agent_id`.

mod common;

use common::live::{env, run, Env};
use common::stderr;
use pt_agent::agent_id::{agent_id, AgentSpec};
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::prompt::SYSTEM_PROMPT;
use rust_decimal::Decimal;

fn set_id(e: &Env, id: &str) {
    let text = std::fs::read_to_string(&e.cfg).unwrap();
    let text = text.replacen("[strategy]\n", &format!("[strategy]\nid = \"{id}\"\n"), 1);
    std::fs::write(&e.cfg, text).unwrap();
}

fn set_stage(e: &Env, stage: &str) {
    std::fs::write(
        &e.owner,
        format!("stage = \"{stage}\"\nstrategy_allowlist = [\"tsmom-v1\"]\n"),
    )
    .unwrap();
}

fn error_message(out: &std::process::Output) -> String {
    let err = stderr(out);
    let lines: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(lines.len(), 1, "stderr: {err}");
    let v: serde_json::Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(v["level"], "error", "{err}");
    v["message"].as_str().expect("message field").to_string()
}

fn expected(id: &str) -> String {
    format!(
        "strategy.id is {id:?}; this binary runs only {} and the configured agent",
        pt_strategy::registry::IDS.join(", ")
    )
}

#[test]
fn run_at_stage_ingest_accepts_a_registry_id() {
    // R-764: strategy.id = "sma10-v1" at stage ingest exits 0
    let e = env();
    set_stage(&e, "ingest");
    set_id(&e, "sma10-v1");
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
}

#[test]
fn run_at_stage_ingest_accepts_every_registry_id() {
    // R-764: any registry ID
    for id in pt_strategy::registry::IDS {
        let e = env();
        set_stage(&e, "ingest");
        set_id(&e, id);
        let out = run(&e, &["run"]);
        assert_eq!(out.status.code(), Some(0), "{id}: {}", stderr(&out));
    }
}

#[test]
fn run_refuses_an_id_that_is_neither_registry_nor_agent_with_the_full_message() {
    // R-764: "agent-0000000000000000" (not the current ID) and "nope"
    for id in ["agent-0000000000000000", "nope"] {
        let e = env();
        set_stage(&e, "ingest");
        set_id(&e, id);
        let out = run(&e, &["run"]);
        assert_eq!(out.status.code(), Some(1), "{id}: {}", stderr(&out));
        assert_eq!(error_message(&out), expected(id));
        assert!(!e.dir.path().join("test.sqlite").exists(), "store opened");
        assert!(e.mock.requests().is_empty());
    }
}

#[test]
fn report_and_signoff_report_refuse_a_foreign_id_before_the_store_is_opened() {
    // R-764: the same refusal for the other commands that need a running strategy
    for args in [&["report"][..], &["signoff", "report"][..]] {
        let e = env();
        set_id(&e, "nope");
        let out = run(&e, args);
        assert_eq!(out.status.code(), Some(1), "{args:?}: {}", stderr(&out));
        assert_eq!(error_message(&out), expected("nope"));
        assert!(!e.dir.path().join("test.sqlite").exists());
    }
}

#[test]
fn run_at_stage_ingest_accepts_the_current_agent_id() {
    // R-764: strategy.id equal to the output of `trader agent id` is accepted
    let e = env();
    set_stage(&e, "ingest");
    let mut text = std::fs::read_to_string(&e.cfg).unwrap();
    text.push_str(&format!(
        "\n[agent]\nenabled = true\ntools = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n\n[model]\n\
         endpoint = \"http://127.0.0.1:9\"\nname = \"m\"\nweights_sha256 = \"{}\"\n\
         training_cutoff = \"2024-01-31\"\ntemperature = 0\nseeds = [1, 2]\nmax_tokens = 1024\n",
        "a".repeat(64)
    ));
    std::fs::write(&e.cfg, text).unwrap();
    let tools = ["tsmom-v1".to_string(), "bh-volscaled-v1".to_string()];
    let id = agent_id(&AgentSpec {
        model_name: "m",
        weights_sha256: &"a".repeat(64),
        prompt_sha256: &sha256_hex(SYSTEM_PROMPT),
        bundle_version: BUNDLE_VERSION,
        tools: &tools,
        temperature: Decimal::ZERO,
        seeds: &[1, 2],
        max_tokens: 1024,
        max_tool_calls: 8,
    });
    assert!(id.starts_with("agent-") && id.len() == 22, "{id}");
    set_id(&e, &id);
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    // Replace the `id` line rather than add a second one: a duplicate key would fail the
    // parse and exit 1 for a reason other than the refusal.
    let other = "agent-0000000000000000";
    let text = std::fs::read_to_string(&e.cfg).unwrap();
    let current = format!("[strategy]\nid = \"{id}\"\n");
    assert!(text.contains(&current), "{text}");
    let text = text.replacen(&current, &format!("[strategy]\nid = \"{other}\"\n"), 1);
    std::fs::write(&e.cfg, text).unwrap();
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(&out));
    assert_eq!(error_message(&out), expected(other));
}
