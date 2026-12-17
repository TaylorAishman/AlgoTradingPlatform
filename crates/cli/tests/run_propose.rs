//! R-762 (D-125, D-160, S2-R27): `trader run` records the session's proposals after an `ok`
//! cycle when `agent.enabled` and the stage allows a dry run.

mod common;

use common::live::{d, env, run, Env};
use common::{stderr, stdout};
use pt_mock_model::server::MockModel;
use pt_store::db::Store;

/// The live config with the agent section, `agent.enabled` as given, and a `[model]` on `mock`.
fn write_config(e: &Env, mock: &MockModel, enabled: bool) {
    let live = std::fs::read_to_string(&e.cfg).unwrap();
    let text = format!(
        "{live}\n[agent]\nenabled = {enabled}\ntools = [\"tsmom-v1\"]\n\n[model]\nendpoint = \"{}\"\nname = \"m\"\nweights_sha256 = \"{}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
        mock.url(),
        "a".repeat(64)
    );
    std::fs::write(&e.cfg, text).unwrap();
}

/// Sets the stage of the owner file, keeping its other keys.
fn set_stage(e: &Env, stage: &str) {
    let text = std::fs::read_to_string(&e.owner).unwrap();
    let rest = text.split_once('\n').unwrap().1;
    std::fs::write(&e.owner, format!("stage = \"{stage}\"\n{rest}")).unwrap();
}

fn store(e: &Env) -> Store {
    Store::open(&e.dir.path().join("test.sqlite")).unwrap()
}

/// The stored (seed, status, session) triples of every proposal of every bundle.
fn proposals(e: &Env) -> Vec<(i64, String, String)> {
    let store = store(e);
    let mut out = Vec::new();
    for bundle in store.bundles(None).unwrap() {
        for p in store.proposals(&bundle.agent_id).unwrap() {
            out.push((p.seed, p.status, p.session.to_string()));
        }
    }
    out
}

/// The line of a run without its run id.
fn after_run_id(out: &std::process::Output) -> String {
    let text = stdout(out);
    let (head, tail) = text.trim_end().split_once(' ').expect("`run <id> ...`");
    assert_eq!(head, "run");
    tail.split_once(' ')
        .expect("an id then a status")
        .1
        .to_string()
}

/// A fixture at `stage` with the agent `enabled`, and its model mock.
fn fixture(stage: &str, enabled: bool) -> (Env, MockModel) {
    let e = env();
    set_stage(&e, stage);
    let mock = MockModel::start();
    write_config(&e, &mock, enabled);
    (e, mock)
}

#[test]
fn ok_run_at_dry_run_stores_proposals_for_the_last_session_once() {
    // R-762: one run stores both seeds for 2024-03-01; a second run stores no more
    let (e, mock) = fixture("dry_run", true);
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(after_run_id(&out).starts_with("ok: "), "{}", stdout(&out));
    let session = d(3, 1).to_string();
    assert_eq!(
        proposals(&e),
        [
            (1, "valid".to_string(), session.clone()),
            (2, "valid".to_string(), session)
        ]
    );
    assert_eq!(store(&e).bundles(None).unwrap().len(), 1);
    assert_eq!(mock.requests().len(), 2);

    let again = run(&e, &["run"]);
    assert_eq!(again.status.code(), Some(0), "stderr: {}", stderr(&again));
    assert_eq!(proposals(&e).len(), 2);
    assert_eq!(store(&e).bundles(None).unwrap().len(), 1);
    assert_eq!(mock.requests().len(), 2);
}

#[test]
fn run_with_the_agent_prints_the_same_line_and_code_as_without() {
    // R-762, R-763: the proposal changes neither the output line nor the exit code
    let (on, _mock_on) = fixture("dry_run", true);
    let (off, _mock_off) = fixture("dry_run", false);
    let with = run(&on, &["run"]);
    let without = run(&off, &["run"]);
    assert_eq!(with.status.code(), without.status.code());
    assert_eq!(after_run_id(&with), after_run_id(&without));
}

#[test]
fn run_at_stage_ingest_sends_no_model_request() {
    // R-762 edge: stage `ingest` does not allow a dry run
    let (e, mock) = fixture("ingest", true);
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(mock.requests().is_empty());
    assert!(store(&e).bundles(None).unwrap().is_empty());
}

#[test]
fn halted_run_sends_no_model_request() {
    // R-762 edge: the cycle ended `halted` (stage `paper` allows a dry run)
    let (e, mock) = fixture("paper", true);
    store(&e)
        .set_halt("manual", "holiday", chrono::Utc::now())
        .unwrap();
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(2), "stderr: {}", stderr(&out));
    assert!(mock.requests().is_empty());
    assert!(store(&e).bundles(None).unwrap().is_empty());
}

#[test]
fn run_with_the_agent_disabled_records_nothing() {
    // R-762 edge: `agent.enabled = false`
    let (e, mock) = fixture("dry_run", false);
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert!(mock.requests().is_empty());
    assert!(store(&e).bundles(None).unwrap().is_empty());
    assert!(proposals(&e).is_empty());
}

#[test]
fn failed_run_sends_no_model_request() {
    // R-762 edge: the cycle ended `failed` (the broker refuses every request); the stored
    // calendar through 2024-03-01 gives `propose` a session, so only the cycle result stops it
    let (e, mock) = fixture("dry_run", true);
    let mut days = common::live::sessions();
    days.push(d(3, 1));
    store(&e).put_sessions(&days).unwrap();
    e.mock.fail_next(1000, 401);
    let out = run(&e, &["run"]);
    assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(&out));
    assert!(
        after_run_id(&out).starts_with("failed:"),
        "{}",
        stdout(&out)
    );
    assert!(!e.mock.requests().is_empty(), "stderr: {}", stderr(&out));
    assert!(mock.requests().is_empty());
    assert!(store(&e).bundles(None).unwrap().is_empty());
}
