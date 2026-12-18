//! R-1086, R-1087 (D-375, D-364; `decisions.md` Q-R56, "Revision 27" A4): the store of
//! `trader agent report` pinned as built by R94. It runs at any stage, creates a missing
//! store file before refusing it, and refuses a `backfilled` sum above `u64::MAX`.

mod common;

use std::path::PathBuf;
use std::process::{Command, Output};

use chrono::{DateTime, Duration, NaiveDate, Utc};
use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_agent::bundle::sha256_hex;
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::agent::NewBundle;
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

/// An env at stage `dry_run` with proposals on three sessions, then the bars (R-1086 (1)).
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

fn dir(e: &AgentEnv) -> PathBuf {
    e.db.parent().unwrap().to_path_buf()
}

fn out_dir(e: &AgentEnv) -> PathBuf {
    dir(e).join("reports")
}

/// `trader agent report` on the config of `e`, with its own home and an owner file at `stage`.
fn report_at(e: &AgentEnv, stage: &str) -> Output {
    let home = tempfile::tempdir().unwrap();
    let owner = home.path().join("owner.toml");
    std::fs::write(
        &owner,
        format!("stage = \"{stage}\"\nstrategy_allowlist = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n"),
    )
    .unwrap();
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .arg("--config")
        .arg(dir(e).join("cfg.toml"))
        .args(["agent", "report"])
        .current_dir(dir(e))
        .env("HOME", home.path())
        .env("PT_OWNER_FILE", &owner)
        .env_remove("PT_CONFIG")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .unwrap()
}

fn put_body(store: &Store, agent_id: &str, body: &str) {
    let sha = sha256_hex(body);
    let cut_at: DateTime<Utc> = "2024-03-01T21:00:00Z".parse().unwrap();
    let created_at: DateTime<Utc> = "2024-03-01T22:30:00Z".parse().unwrap();
    let stored = store
        .put_bundle(&NewBundle {
            sha256: &sha,
            agent_id,
            session: day("2024-03-01"),
            cut_at,
            created_at,
            version: 1,
            body: body.as_bytes(),
        })
        .unwrap();
    assert!(stored, "{body}");
}

#[test]
fn report_runs_at_the_backtest_stage_and_registers_one_trial() {
    // R-1086 (1): a stage `backtest` owner file, exit 0, the JSON path, one trial row.
    let e = proposed();
    let out = report_at(&e, "backtest");
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let path = out_dir(&e).join("agent-report.json");
    assert_eq!(stdout(&out), format!("{}\n", path.display()));
    assert!(path.is_file());
    let trials = Store::open(&e.db).unwrap().trials("agent").unwrap();
    assert_eq!(trials.len(), 1);
}

#[test]
fn report_with_a_missing_store_creates_it_then_refuses() {
    // R-1086 (2): no proposal, `db_path` in a directory that does not exist.
    let e = setup("dry_run", true, None);
    let out = e.trader(&["agent", "id"]);
    let id = stdout(&out).lines().next().unwrap().to_string();
    let fresh = dir(&e).join("fresh").join("t.sqlite");
    assert!(!fresh.parent().unwrap().exists());
    let cfg = dir(&e).join("cfg.toml");
    let from = format!("db_path = \"{}\"", e.db.display());
    let text = std::fs::read_to_string(&cfg).unwrap();
    assert_eq!(text.matches(&from).count(), 1);
    let to = format!("db_path = \"{}\"", fresh.display());
    std::fs::write(&cfg, text.replace(&from, &to)).unwrap();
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
    assert!(fresh.is_file(), "{}", fresh.display());
    assert!(!out_dir(&e).join("agent-report.json").exists());
}

#[test]
fn report_refuses_a_backfilled_sum_above_u64_max_and_writes_nothing() {
    // R-1087: `u64::MAX` plus 1 over the stored bundles; no file, no trial row.
    let e = proposed();
    let store = Store::open(&e.db).unwrap();
    let id = store.bundles(None).unwrap()[0].agent_id.clone();
    put_body(&store, &id, r#"{"backfilled":18446744073709551615}"#);
    put_body(&store, &id, r#"{"backfilled":1}"#);
    let out = e.trader(&["agent", "report"]);
    assert_eq!(out.status.code(), Some(1), "{}", stderr(&out));
    assert_eq!(stdout(&out), "");
    let err = stderr(&out);
    assert_eq!(err.lines().count(), 1, "{err}");
    let line: Value = serde_json::from_str(err.trim_end()).unwrap();
    assert_eq!(line["level"], "error", "{err}");
    assert!(!out_dir(&e).join("agent-report.json").exists());
    assert!(!out_dir(&e).join("agent-report.md").exists());
    assert_eq!(store.trials("agent").unwrap(), vec![]);
}
