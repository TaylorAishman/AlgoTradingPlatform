//! R-1037: `config_agent_id` returns the agent ID of a config, and `propose` and
//! `verify_bundles` take the agent ID from it (D-344, D-128; ST-48).

mod common;

use std::path::Path;

use common::{empty_view, Setup};
use pt_agent::agent_id::{agent_id, config_agent_id, AgentSpec};
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::error::AgentError;
use pt_agent::prompt::SYSTEM_PROMPT;
use pt_agent::run::verify_bundles;
use pt_config::config::Config;
use rust_decimal::Decimal;

/// The spec of the requirement, written from the public fields of the config.
fn expected(cfg: &Config) -> String {
    let seeds: Vec<i64> = cfg
        .model
        .seeds
        .iter()
        .map(|s| i64::try_from(*s).expect("a seed"))
        .collect();
    agent_id(&AgentSpec {
        model_name: &cfg.model.name,
        weights_sha256: &cfg.model.weights_sha256,
        prompt_sha256: &sha256_hex(SYSTEM_PROMPT),
        bundle_version: BUNDLE_VERSION,
        tools: &cfg.agent.tools,
        temperature: cfg.model.temperature,
        seeds: &seeds,
        max_tokens: cfg.model.max_tokens,
        max_tool_calls: cfg.agent.max_tool_calls,
    })
}

fn id_after(change: impl Fn(&mut Config)) -> String {
    let mut cfg = Setup::new().cfg;
    change(&mut cfg);
    config_agent_id(&cfg).expect("an agent id")
}

fn base_id() -> String {
    config_agent_id(&Setup::new().cfg).expect("an agent id")
}

#[test]
fn fixture_config_gives_the_id_of_its_spec() {
    let s = Setup::new();
    let id = config_agent_id(&s.cfg).expect("an agent id");
    assert_eq!(id, expected(&s.cfg));
    assert_eq!(id, s.agent_id());
    let hex = id.strip_prefix("agent-").expect("the prefix");
    assert_eq!(hex.len(), 16);
    assert!(hex
        .chars()
        .all(|c| c.is_ascii_digit() || ('a'..='f').contains(&c)));
}

#[test]
fn each_changed_component_gives_another_id() {
    let base = base_id();
    let changes: Vec<(&str, String)> = vec![
        ("name", id_after(|c| c.model.name = "other".to_string())),
        (
            "weights",
            id_after(|c| c.model.weights_sha256 = "b".repeat(64)),
        ),
        ("tools", id_after(|c| c.agent.tools.truncate(1))),
        (
            "temperature",
            id_after(|c| c.model.temperature = "0.8".parse::<Decimal>().expect("a decimal")),
        ),
        ("seeds", id_after(|c| c.model.seeds = vec![2, 1])),
        ("max_tokens", id_after(|c| c.model.max_tokens = 513)),
        ("max_tool_calls", id_after(|c| c.agent.max_tool_calls = 9)),
    ];
    for (name, id) in &changes {
        assert_ne!(*id, base, "{name} is part of the agent id");
    }
    let mut ids: Vec<&String> = changes.iter().map(|(_, id)| id).collect();
    ids.sort();
    ids.dedup();
    assert_eq!(ids.len(), changes.len());
}

#[test]
fn keys_outside_the_id_leave_it_unchanged() {
    let base = base_id();
    let same = [
        id_after(|c| c.model.temperature = "0.70".parse::<Decimal>().expect("a decimal")),
        id_after(|c| c.agent.tools.reverse()),
        id_after(|c| c.model.endpoint = "http://127.0.0.1:1".to_string()),
        id_after(|c| c.model.timeout_secs += 1),
        id_after(|c| c.agent.max_bundle_bytes = 1000),
        id_after(|c| c.agent.price_sessions = 5),
    ];
    for id in &same {
        assert_eq!(*id, base);
    }
}

#[test]
fn seed_above_i64_max_is_invalid() {
    let mut cfg = Setup::new().cfg;
    cfg.model.seeds = vec![1, 9_223_372_036_854_775_808];
    assert!(matches!(config_agent_id(&cfg), Err(AgentError::Invalid(_))));
}

#[test]
fn propose_and_verify_bundles_use_the_config_id() {
    let s = Setup::new();
    let id = config_agent_id(&s.cfg).expect("an agent id");

    let report = s.propose(&empty_view).expect("propose");

    assert_eq!(report.agent_id, id);
    assert_eq!(s.mock.requests().len(), 2);
    let bundles = s.store.bundles(None).expect("bundles");
    assert_eq!(bundles.len(), 1);
    assert_eq!(bundles[0].agent_id, id);
    let calls = s.store.model_calls(&id).expect("calls");
    assert_eq!(calls.len(), 2);
    assert!(calls.iter().all(|c| c.agent_id == id));
    let proposals = s.store.proposals(&id).expect("proposals");
    assert_eq!(proposals.len(), 2);
    assert!(proposals.iter().all(|p| p.agent_id == id));
    assert_eq!(
        verify_bundles(&s.store, &s.cfg).expect("verify"),
        Vec::<String>::new()
    );
}

fn rust_files(dir: &Path) -> Vec<std::path::PathBuf> {
    std::fs::read_dir(dir)
        .expect("a directory")
        .flat_map(|entry| {
            let path = entry.expect("an entry").path();
            if path.is_dir() {
                rust_files(&path)
            } else if path.extension().is_some_and(|e| e == "rs") {
                vec![path]
            } else {
                Vec::new()
            }
        })
        .collect()
}

#[test]
fn only_agent_id_rs_builds_an_agent_spec() {
    let src = Path::new(env!("CARGO_MANIFEST_DIR")).join("src");
    let mut holders: Vec<String> = rust_files(&src)
        .iter()
        .filter(|p| {
            std::fs::read_to_string(p)
                .expect("a source file")
                .contains("AgentSpec {")
        })
        .map(|p| {
            p.file_name()
                .expect("a name")
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    holders.sort();
    assert_eq!(holders, vec!["agent_id.rs".to_string()]);
}
