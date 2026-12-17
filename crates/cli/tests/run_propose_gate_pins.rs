//! R-1094, R-1095 (D-374, D-377, D-380): the primary seed gate of step (c) of `trader run`, as
//! built. Pin tests: every case passes on the code of R97.

mod common;

use chrono::NaiveDate;
use common::live::{env, run, Env};
use common::{stderr, stdout};
use pt_agent::bundle::sha256_hex;
use pt_mock_model::server::MockModel;
use pt_store::agent::{NewBundle, NewProposal};
use pt_store::db::Store;

const BODY: &str = r#"{"strategies":[{"allocatable":true,"id":"tsmom-v1"}]}"#;

/// The run pin fixture at stage `dry_run` with the agent tables and no `[ingest]` table.
fn fixture() -> (Env, MockModel) {
    let e = env();
    let owner = std::fs::read_to_string(&e.owner).unwrap();
    let rest = owner.split_once('\n').unwrap().1;
    std::fs::write(&e.owner, format!("stage = \"dry_run\"\n{rest}")).unwrap();
    let mock = MockModel::start();
    let live = std::fs::read_to_string(&e.cfg).unwrap();
    let text = format!(
        "{live}\n[agent]\nenabled = true\ntools = [\"tsmom-v1\"]\n\n[model]\nendpoint = \"{}\"\nname = \"m\"\nweights_sha256 = \"{}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
        mock.url(),
        "a".repeat(64)
    );
    std::fs::write(&e.cfg, text).unwrap();
    (e, mock)
}

fn store(e: &Env) -> Store {
    Store::open(&e.dir.path().join("test.sqlite")).unwrap()
}

/// The first line of `trader agent id`.
fn agent_id(e: &Env) -> String {
    let out = run(e, &["agent", "id"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    stdout(&out).lines().next().unwrap().to_string()
}

/// The stored bundle of `day` and the stored proposal (`day`, `seed`).
fn store_proposal(e: &Env, day: &str, seed: i64) {
    let id = agent_id(e);
    let session: NaiveDate = day.parse().unwrap();
    let sha = sha256_hex(BODY);
    let s = store(e);
    s.put_bundle(&NewBundle {
        sha256: &sha,
        agent_id: &id,
        session,
        cut_at: format!("{day}T21:00:00Z").parse().unwrap(),
        created_at: format!("{day}T22:30:00Z").parse().unwrap(),
        version: 1,
        body: BODY.as_bytes(),
    })
    .unwrap();
    s.put_proposal(&NewProposal {
        agent_id: &id,
        session,
        seed,
        bundle_sha256: &sha,
        status: "valid",
        reason: None,
        allocation_json: Some(r#"{"allocation":{},"cash":"1"}"#),
        allocatable_json: r#"["tsmom-v1"]"#,
        created_at: format!("{day}T22:31:00Z").parse().unwrap(),
    })
    .unwrap();
}

/// The (seed, status, session) triples of `Store::proposals(<id>)`.
fn proposals(e: &Env) -> Vec<(i64, String, String)> {
    let id = agent_id(e);
    store(e)
        .proposals(&id)
        .unwrap()
        .into_iter()
        .map(|p| (p.seed, p.status, p.session.to_string()))
        .collect()
}

fn triple(seed: i64, day: &str) -> (i64, String, String) {
    (seed, "valid".to_string(), day.to_string())
}

/// The line of standard output after the run id.
fn after_run_id(out: &std::process::Output) -> String {
    let text = stdout(out);
    let mut parts = text.trim_end().splitn(3, ' ');
    assert_eq!(parts.next(), Some("run"));
    parts.next().expect("a run id");
    parts.next().expect("a status line").to_string()
}

/// The `seed` of the JSON body of each model request.
fn seeds(mock: &MockModel) -> Vec<i64> {
    mock.requests()
        .iter()
        .map(|r| {
            let v: serde_json::Value = serde_json::from_str(r).unwrap();
            v["seed"].as_i64().unwrap()
        })
        .collect()
}

fn assert_ok_run(out: &std::process::Output) {
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(out));
    assert!(after_run_id(out).starts_with("ok: "), "{}", stdout(out));
}

#[test]
fn stored_primary_seed_stops_propose_and_the_secondary_stays_missing() {
    // R-1094 cases 1 to 3; kills 242:55 `==` to `!=` (case 1 would call propose)
    let (e, mock) = fixture();
    store_proposal(&e, "2024-03-01", 1);

    let first = run(&e, &["run"]);
    assert_ok_run(&first);
    assert!(mock.requests().is_empty());
    assert!(!stderr(&first)
        .lines()
        .filter_map(|l| serde_json::from_str::<serde_json::Value>(l).ok())
        .filter(|v| v["level"] == "error")
        .any(|v| v["message"].as_str().unwrap().starts_with("agent propose")));
    assert_eq!(proposals(&e), [triple(1, "2024-03-01")]);

    let second = run(&e, &["run"]);
    assert_ok_run(&second);
    assert!(mock.requests().is_empty());
    assert_eq!(proposals(&e), [triple(1, "2024-03-01")]);

    let out = run(&e, &["agent", "propose", "--session", "2024-03-01"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let id = agent_id(&e);
    assert_eq!(
        stdout(&out),
        format!("proposal {id} 2024-03-01 seed=1 valid\nproposal {id} 2024-03-01 seed=2 valid\n")
    );
    assert_eq!(seeds(&mock), [2]);
    assert_eq!(
        proposals(&e),
        [triple(1, "2024-03-01"), triple(2, "2024-03-01")]
    );
}

#[test]
fn stored_secondary_seed_alone_does_not_stop_propose() {
    // R-1095 case 1; kills 242:55 `==` to `!=` and 242:39 `&&` to `||`
    // (a session match alone would stop the call)
    let (e, mock) = fixture();
    store_proposal(&e, "2024-03-01", 2);
    let out = run(&e, &["run"]);
    assert_ok_run(&out);
    assert_eq!(seeds(&mock), [1]);
    assert_eq!(
        proposals(&e),
        [triple(1, "2024-03-01"), triple(2, "2024-03-01")]
    );
}

#[test]
fn stored_primary_seed_of_an_earlier_session_does_not_stop_propose() {
    // R-1095 case 2; kills 242:39 `&&` to `||` (a seed match alone would stop the call)
    let (e, mock) = fixture();
    store_proposal(&e, "2024-02-29", 1);
    let out = run(&e, &["run"]);
    assert_ok_run(&out);
    assert_eq!(seeds(&mock), [1, 2]);
    assert_eq!(
        proposals(&e),
        [
            triple(1, "2024-02-29"),
            triple(1, "2024-03-01"),
            triple(2, "2024-03-01")
        ]
    );
}
