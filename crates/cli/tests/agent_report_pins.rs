//! R-1083 (D-369, D-154; `decisions.md` Q-R54, Arch 6.10): `trader agent report` does not read
//! `agent.enabled`, pinned as built. Both cases run at stage `dry_run`.

mod common;

use std::path::PathBuf;

use chrono::{Duration, NaiveDate, Utc};
use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::db::Store;
use pt_store::market::BarRow;
use rust_decimal::Decimal;
use serde_json::Value;

/// The sessions of the proposals; 2024-03-06 only holds the bars of the last scored session.
const PROPOSED: [&str; 3] = ["2024-03-01", "2024-03-04", "2024-03-05"];
const EXTRA_SESSIONS: [&str; 3] = ["2024-03-04", "2024-03-05", "2024-03-06"];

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

/// An env with proposals on three sessions, recorded with the agent enabled, then the bars.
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

/// Rewrites the one line `enabled = true` of `cfg.toml` to `enabled = false`.
fn disable_agent(e: &AgentEnv) {
    let cfg = e.db.parent().unwrap().join("cfg.toml");
    let text = std::fs::read_to_string(&cfg).unwrap();
    assert_eq!(text.matches("enabled = true").count(), 1);
    std::fs::write(&cfg, text.replace("enabled = true", "enabled = false")).unwrap();
}

#[test]
fn disabled_agent_without_proposals_is_refused_for_the_proposals_not_the_flag() {
    // R-1083 (1): exit 1, `no proposals for <id>`, never `agent is not enabled`.
    let e = setup("dry_run", true, None);
    let out = e.trader(&["agent", "id"]);
    let id = stdout(&out).lines().next().unwrap().to_string();
    disable_agent(&e);
    let out = e.trader(&["agent", "report"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let err = stderr(&out);
    assert_eq!(err.lines().count(), 1, "{err}");
    let line: Value = serde_json::from_str(err.trim_end()).unwrap();
    assert_eq!(line["level"], "error", "{err}");
    let message = line["message"].as_str().unwrap();
    assert!(
        message.contains(&format!("no proposals for {id}")),
        "{message}"
    );
    assert!(!message.contains("agent is not enabled"), "{message}");
    assert!(!out_dir(&e).join("agent-report.json").exists());
    assert_eq!(e.mock.requests(), Vec::<String>::new());
}

#[test]
fn disabled_agent_reports_proposals_recorded_while_enabled() {
    // R-1083 (2): exit 0, the JSON path printed, the stored agent ID, one trial row.
    let e = proposed();
    let store = Store::open(&e.db).unwrap();
    let id = store.bundles(None).unwrap()[0].agent_id.clone();
    let requests = e.mock.requests();
    disable_agent(&e);
    let out = e.trader(&["agent", "report"]);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let path = out_dir(&e).join("agent-report.json");
    assert_eq!(stdout(&out), format!("{}\n", path.display()));
    let json: Value = serde_json::from_str(&std::fs::read_to_string(&path).unwrap()).unwrap();
    assert_eq!(json["agent_id"], serde_json::json!(id));
    let trials = store.trials("agent").unwrap();
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].trial_hash, id);
    assert_eq!(e.mock.requests(), requests);
}
