//! R-861 (D-154, D-364, Arch 6.10 "`trader agent report`, exact"): `trader agent report` writes
//! the report files, sets `bundle_mismatches` and `backfilled_records`, prints the JSON path and
//! registers the agent as one trial.

mod common;

use std::path::PathBuf;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_agent::bundle::sha256_hex;
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::agent::{BundleRow, NewBundle, NewProposal};
use pt_store::db::Store;
use pt_store::market::BarRow;
use rust_decimal::Decimal;
use serde_json::{json, Value};

/// The sessions of the proposals; 2024-03-06 only holds the bars of the last scored session.
const PROPOSED: [&str; 3] = ["2024-03-01", "2024-03-04", "2024-03-05"];
const EXTRA_SESSIONS: [&str; 3] = ["2024-03-04", "2024-03-05", "2024-03-06"];
/// The top-level keys of the report JSON (R-853, Arch 6.12), in byte order.
const REPORT_KEYS: [&str; 23] = [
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

fn day(text: &str) -> NaiveDate {
    text.parse().unwrap()
}

/// Closes that differ from one session to the next, so the excess returns are not constant.
fn bars(symbol: &str, closes: [i64; 6]) -> Vec<BarRow> {
    let dates = [
        "2024-02-29",
        "2024-03-01",
        "2024-03-04",
        "2024-03-05",
        "2024-03-06",
        "2999-01-04",
    ];
    let price = |n: i64| Price::new(Decimal::new(n, 0)).unwrap();
    dates
        .iter()
        .zip(closes)
        .map(|(d, close)| BarRow {
            bar: Bar {
                symbol: Symbol::new(symbol).unwrap(),
                date: day(d),
                open: price(close),
                high: price(close),
                low: price(close),
                close: price(close),
                volume: 1_000,
            },
            adjustment: Adjustment::All,
            feed: "sip".into(),
        })
        .collect()
}

/// An env with proposals on three sessions, stored before the bars so no bundle holds a bar.
fn proposed() -> AgentEnv {
    let e = setup("dry_run", true, None);
    let extra: Vec<NaiveDate> = EXTRA_SESSIONS.iter().map(|d| day(d)).collect();
    let store = Store::open(&e.db).unwrap();
    store.put_sessions(&extra).unwrap();
    for session in PROPOSED {
        let out = e.trader(&["agent", "propose", "--session", session]);
        assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    }
    let mut rows = bars("SPY", [100, 101, 103, 102, 105, 106]);
    rows.extend(bars("BIL", [100, 100, 101, 101, 103, 103]));
    store
        .upsert_bars(&rows, Utc::now() + Duration::seconds(2))
        .unwrap();
    e
}

fn out_dir(e: &AgentEnv) -> PathBuf {
    e.db.parent().unwrap().join("reports")
}

fn agent_id(e: &AgentEnv) -> String {
    Store::open(&e.db).unwrap().bundles(None).unwrap()[0]
        .agent_id
        .clone()
}

fn stored(e: &AgentEnv) -> Vec<BundleRow> {
    let id = agent_id(e);
    Store::open(&e.db).unwrap().bundles(Some(&id)).unwrap()
}

/// `B`: the sum of the top-level `backfilled` numbers of the stored bundles of the agent ID.
fn backfilled_sum(e: &AgentEnv) -> u64 {
    stored(e)
        .iter()
        .map(|r| {
            let v: Value = serde_json::from_slice(&r.body).unwrap();
            v["backfilled"].as_u64().unwrap()
        })
        .sum()
}

fn put_body(e: &AgentEnv, row: &BundleRow, agent_id: &str, body: &str) {
    let sha = sha256_hex(body);
    let stored = Store::open(&e.db)
        .unwrap()
        .put_bundle(&NewBundle {
            sha256: &sha,
            agent_id,
            session: row.session,
            cut_at: row.cut_at,
            created_at: row.created_at,
            version: row.version,
            body: body.as_bytes(),
        })
        .unwrap();
    assert!(stored);
}

/// Runs `agent report`, asserts exit 0 and the printed path, and returns the JSON read back.
fn report_ok(e: &AgentEnv) -> Value {
    let out = e.trader(&["agent", "report"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let path = out_dir(e).join("agent-report.json");
    assert_eq!(stdout(&out), format!("{}\n", path.display()));
    serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap()
}

/// Asserts exit 1, an empty standard output, one `error` line and no report file or trial.
fn assert_refused(e: &AgentEnv) -> String {
    let out = e.trader(&["agent", "report"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let err = stderr(&out);
    let lines: Vec<&str> = err.lines().collect();
    assert_eq!(lines.len(), 1, "{err}");
    let line: Value = serde_json::from_str(lines[0]).unwrap();
    assert_eq!(line["level"], "error", "{err}");
    assert!(!out_dir(e).join("agent-report.json").exists());
    assert!(!out_dir(e).join("agent-report.md").exists());
    assert_eq!(Store::open(&e.db).unwrap().trials("agent").unwrap(), vec![]);
    line["message"].as_str().unwrap().to_string()
}

#[test]
fn report_after_proposals_writes_both_files_and_one_trial() {
    // R-861: the path is printed, both files exist, the keys of R-853 are there, one trial row;
    // (a) 0 mismatches, a passing fidelity criterion and `backfilled_records` B.
    let e = proposed();
    let id = agent_id(&e);
    let json = report_ok(&e);
    assert!(out_dir(&e).join("agent-report.md").is_file());
    let mut keys: Vec<&str> = json
        .as_object()
        .unwrap()
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(keys, REPORT_KEYS);
    assert_eq!(json["agent_id"], json!(id));
    assert_eq!(json["scored_sessions"], json!(2));
    assert_eq!(json["proposals"], json!(2));
    assert_eq!(json["bundle_mismatches"], json!(0));
    assert_eq!(json["signoff"]["fidelity"]["pass"], json!(true));
    assert_eq!(json["backfilled_records"], json!(backfilled_sum(&e)));
    let trials = Store::open(&e.db).unwrap().trials("agent").unwrap();
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].trial_hash, id);
    assert_eq!(trials[0].n_obs, 2);
}

#[test]
fn report_counts_a_changed_bundle_and_fails_the_verdict_with_exit_zero() {
    // R-861 (b): a stored copy with `backfilled` b + 7: 1 mismatch, fidelity fails, verdict
    // `fail`, `backfilled_records` B + b + 7, still exit 0.
    let e = proposed();
    let base = backfilled_sum(&e);
    let row = stored(&e).remove(0);
    let mut body: Value = serde_json::from_slice(&row.body).unwrap();
    let b = body["backfilled"].as_u64().unwrap();
    body["backfilled"] = json!(b + 7);
    put_body(&e, &row, &row.agent_id, &body.to_string());
    let json = report_ok(&e);
    assert_eq!(json["bundle_mismatches"], json!(1));
    assert_eq!(json["signoff"]["fidelity"]["pass"], json!(false));
    assert_eq!(json["signoff"]["verdict"], json!("fail"));
    assert_eq!(json["backfilled_records"], json!(base + b + 7));
}

#[test]
fn report_counts_bodies_that_are_no_bundle_as_mismatches_adding_nothing() {
    // R-861 (c): `not json` and `{"backfilled":-1}` are 2 mismatches and add 0 to B.
    let e = proposed();
    let base = backfilled_sum(&e);
    let row = stored(&e).remove(0);
    put_body(&e, &row, &row.agent_id, "not json");
    put_body(&e, &row, &row.agent_id, r#"{"backfilled":-1}"#);
    let json = report_ok(&e);
    assert_eq!(json["bundle_mismatches"], json!(2));
    assert_eq!(json["backfilled_records"], json!(base));
}

#[test]
fn report_ignores_a_bundle_of_another_agent_id() {
    // R-861 (d): another agent ID adds no mismatch and no backfilled record.
    let e = proposed();
    let base = backfilled_sum(&e);
    let row = stored(&e).remove(0);
    put_body(&e, &row, "agent-0000000000000000", r#"{"backfilled":5}"#);
    let json = report_ok(&e);
    assert_eq!(json["bundle_mismatches"], json!(0));
    assert_eq!(json["backfilled_records"], json!(base));
}

#[test]
fn report_refuses_when_a_previous_allocation_cannot_be_read() {
    // R-861 (e): a valid proposal on the stored session before the first one, whose allocation
    // is `not json`: exit 1, empty stdout, one error line, no file, no trial.
    let e = proposed();
    let rows = stored(&e);
    let created = rows.iter().map(|r| r.created_at).min().unwrap() - Duration::seconds(1);
    let store = Store::open(&e.db).unwrap();
    let id = agent_id(&e);
    let first = store.proposals(&id).unwrap().remove(0);
    let at: DateTime<Utc> = created;
    let stored = store
        .put_proposal(&NewProposal {
            agent_id: &id,
            session: day("2024-02-29"),
            seed: first.seed,
            bundle_sha256: &first.bundle_sha256,
            status: "valid",
            reason: None,
            allocation_json: Some("not json"),
            allocatable_json: &first.allocatable_json,
            created_at: at,
        })
        .unwrap();
    assert!(stored);
    assert_refused(&e);
}

#[test]
fn report_without_a_proposal_refuses_and_names_the_agent_id() {
    // R-861: no proposal: exit 1 with `no proposals for <agent_id>`, nothing written.
    let e = setup("dry_run", true, None);
    let out = e.trader(&["agent", "id"]);
    let id = stdout(&out).lines().next().unwrap().to_string();
    let message = assert_refused(&e);
    assert!(
        message.contains(&format!("no proposals for {id}")),
        "{message}"
    );
}
