//! Policy tests: the agent boundaries (R-867, GR-38 to GR-41).
//!
//! One parser (`Allocation {` only in `agent/src/proposal.rs`), one prompt builder and one wire
//! module (`"role"` only in `agent/src/prompt.rs` and `model/src/wire.rs`), read-only tools (no
//! order, file or process call under `agent/src` or `model/src`), and one loopback-checked client
//! (`is_loopback(` in `model/src/client.rs`, `Agent::config_builder` nowhere else in `model/src`).
//! Every scan passes while the directories do not exist.

use std::fs;
use std::path::{Path, PathBuf};

const FORBIDDEN_CALLS: [&str; 8] = [
    "submit_order",
    "set_order_state",
    "insert_order",
    "cancel_order",
    "std::fs::write",
    "File::create",
    "std::process",
    "pt_live",
];

fn crates_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..")
}

fn collect(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let path = entry.expect("dir entry").path();
        if path.is_dir() {
            collect(&path, out);
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            out.push(path);
        }
    }
}

/// Every `.rs` file under `crates/<krate>/src` as (path relative to that src dir, text).
fn sources(krate: &str) -> Vec<(String, String)> {
    let src = crates_dir().join(krate).join("src");
    let mut paths = Vec::new();
    if src.is_dir() {
        collect(&src, &mut paths);
    }
    paths
        .into_iter()
        .map(|p| {
            let text = fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()));
            let rel = p
                .strip_prefix(&src)
                .expect("under src")
                .to_string_lossy()
                .replace('\\', "/");
            (rel, text)
        })
        .collect()
}

/// Names of the files holding `needle`.
fn files_containing(files: &[(String, String)], needle: &str) -> Vec<String> {
    files
        .iter()
        .filter(|(_, text)| text.contains(needle))
        .map(|(p, _)| p.clone())
        .collect()
}

/// Names of the files holding `needle` that are not in `allowed`.
fn outside(files: &[(String, String)], needle: &str, allowed: &[&str]) -> Vec<String> {
    files_containing(files, needle)
        .into_iter()
        .filter(|f| !allowed.contains(&f.as_str()))
        .collect()
}

/// Forbidden call tokens held by any of `files`, as `file: token`.
fn forbidden_calls(files: &[(String, String)]) -> Vec<String> {
    let mut found = Vec::new();
    for token in FORBIDDEN_CALLS {
        for f in files_containing(files, token) {
            found.push(format!("{f}: {token}"));
        }
    }
    found
}

/// A client file is a stub while it has no `fn` or still holds a placeholder macro.
fn is_stub(text: &str) -> bool {
    !text.contains("fn ") || text.contains("todo!(") || text.contains("unimplemented!(")
}

/// Violations of the client rule over the files of `model/src`.
fn client_violations(files: &[(String, String)]) -> Vec<String> {
    let mut bad = Vec::new();
    if let Some((_, text)) = files.iter().find(|(p, _)| p == "client.rs") {
        if !is_stub(text) && !text.contains("is_loopback(") {
            bad.push("client.rs lacks `is_loopback(`".to_string());
        }
    }
    for f in outside(files, "Agent::config_builder", &["client.rs"]) {
        bad.push(format!("{f} holds `Agent::config_builder`"));
    }
    bad
}

/// `Allocation {` is allowed only in `crates/agent/src/proposal.rs`.
fn allocation_allowed(krate: &str, file: &str) -> bool {
    krate == "agent" && file == "proposal.rs"
}

/// Files of `crates/<krate>/src` holding `Allocation {` where it is not allowed.
fn allocation_violations(krate: &str, files: &[(String, String)]) -> Vec<String> {
    let mut bad = Vec::new();
    for f in files_containing(files, "Allocation {") {
        if !allocation_allowed(krate, &f) {
            bad.push(format!("crates/{krate}/src/{f}"));
        }
    }
    bad
}

fn sample(name: &str, text: &str) -> Vec<(String, String)> {
    vec![(name.to_string(), text.to_string())]
}

// R-867, GR-38
#[test]
fn allocation_literal_occurs_only_in_the_proposal_parser() {
    let mut bad = Vec::new();
    for entry in fs::read_dir(crates_dir()).expect("crates dir") {
        let path = entry.expect("dir entry").path();
        let Some(name) = path.file_name().and_then(|n| n.to_str()).map(String::from) else {
            continue;
        };
        bad.extend(allocation_violations(&name, &sources(&name)));
    }
    assert!(
        bad.is_empty(),
        "`Allocation {{` outside proposal.rs: {bad:?}"
    );
}

// R-867, GR-39
#[test]
fn message_role_is_written_only_in_prompt_and_wire() {
    let agent = outside(&sources("agent"), "\"role\"", &["prompt.rs"]);
    let model = outside(&sources("model"), "\"role\"", &["wire.rs"]);
    assert!(
        agent.is_empty(),
        "`\"role\"` in agent/src outside prompt.rs: {agent:?}"
    );
    assert!(
        model.is_empty(),
        "`\"role\"` in model/src outside wire.rs: {model:?}"
    );
}

// R-867, GR-40
#[test]
fn agent_and_model_sources_hold_no_order_file_or_process_call() {
    let mut bad = forbidden_calls(&sources("agent"));
    bad.extend(forbidden_calls(&sources("model")));
    assert!(bad.is_empty(), "forbidden calls: {bad:?}");
}

// R-867, GR-41
#[test]
fn model_client_checks_loopback_and_is_the_only_agent_builder() {
    let bad = client_violations(&sources("model"));
    assert!(bad.is_empty(), "client violations: {bad:?}");
}

// Self-tests: one rejected and one accepted sample per rule.

#[test]
fn self_test_allocation_rule() {
    let other_file = sample("run.rs", "let a = Allocation { weights };");
    let proposal = sample("proposal.rs", "let a = Allocation { weights };");
    assert_eq!(
        allocation_violations("agent", &other_file),
        vec!["crates/agent/src/run.rs"]
    );
    assert_eq!(
        allocation_violations("strategy", &proposal),
        vec!["crates/strategy/src/proposal.rs"]
    );
    assert!(allocation_violations("agent", &proposal).is_empty());
}

#[test]
fn self_test_role_rule() {
    let bad = sample("run.rs", "json!({\"role\": \"user\"})");
    let ok = sample("prompt.rs", "json!({\"role\": \"user\"})");
    assert_eq!(outside(&bad, "\"role\"", &["prompt.rs"]), vec!["run.rs"]);
    assert!(outside(&ok, "\"role\"", &["prompt.rs"]).is_empty());
}

#[test]
fn self_test_forbidden_call_rule() {
    let bad = sample("tools.rs", "fn f() { std::process::exit(1) }");
    let ok = sample("tools.rs", "fn f() { read_bars() }");
    assert_eq!(forbidden_calls(&bad), vec!["tools.rs: std::process"]);
    assert!(forbidden_calls(&ok).is_empty());
}

#[test]
fn self_test_client_rule() {
    let no_check = sample("client.rs", "fn chat() { connect() }");
    let checked = sample("client.rs", "fn chat() { if is_loopback(h) {} }");
    let stub = sample("client.rs", "fn chat() { todo!() }");
    let stray = sample("other.rs", "let a = Agent::config_builder();");
    assert_eq!(client_violations(&no_check).len(), 1);
    assert!(client_violations(&checked).is_empty());
    assert!(client_violations(&stub).is_empty());
    assert_eq!(client_violations(&stray).len(), 1);
}
