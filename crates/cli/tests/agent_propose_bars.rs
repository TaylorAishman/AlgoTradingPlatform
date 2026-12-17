//! R-895 (D-185, D-133; card research-llm-agents-eval): the `bars` tool of `agent propose` gives
//! the stored adjusted bars in the version fetched at or before the bundle's `created_at`.

mod common;

use chrono::{DateTime, TimeZone, Utc};
use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::db::Store;
use pt_store::market::BarRow;
use rust_decimal::Decimal;

const BARS_CALL: &str = r#"{"choices":[{"message":{"role":"assistant","content":null,"tool_calls":[{"id":"c1","type":"function","function":{"name":"bars","arguments":"{\"symbol\":\"SPY\",\"sessions\":1}"}}]}}],"usage":{"prompt_tokens":1,"completion_tokens":1}}"#;

const CASH: &str = r#"{"choices":[{"message":{"role":"assistant","content":"{\"allocation\":{},\"cash\":\"1\"}"}}],"usage":{"prompt_tokens":1,"completion_tokens":1}}"#;

fn at(y: i32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, 1, 1, 0, 0, 0).unwrap()
}

fn bar_row(close: i64) -> BarRow {
    let price = |v: i64| Price::new(Decimal::from(v)).unwrap();
    BarRow {
        bar: Bar {
            symbol: Symbol::new("SPY").unwrap(),
            date: "2024-03-01".parse().unwrap(),
            open: price(close - 2),
            high: price(close + 1),
            low: price(close - 3),
            close: price(close),
            volume: 1_000,
        },
        adjustment: Adjustment::All,
        feed: "sip".to_string(),
    }
}

fn propose(e: &AgentEnv) -> std::process::Output {
    e.trader(&["agent", "propose", "--session", "2024-03-01"])
}

/// The JSON of the one `tool` message of the second recorded request of seed 1.
fn tool_result(e: &AgentEnv) -> serde_json::Value {
    let bundles = Store::open(&e.db).unwrap().bundles(None).unwrap();
    assert_eq!(bundles.len(), 1);
    let calls = Store::open(&e.db)
        .unwrap()
        .model_calls(&bundles[0].agent_id)
        .unwrap();
    let second: serde_json::Value = serde_json::from_str(&calls[1].request_json).unwrap();
    let tools: Vec<&serde_json::Value> = second["messages"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|m| m["role"] == "tool")
        .collect();
    assert_eq!(tools.len(), 1);
    let inner = tools[0]["content"]
        .as_str()
        .unwrap()
        .strip_prefix("<<<DATA tool>>>\n")
        .and_then(|c| c.strip_suffix("\n<<<END tool>>>"))
        .unwrap();
    serde_json::from_str(inner).unwrap()
}

#[test]
fn bars_tool_gives_the_version_fetched_before_created_at_not_the_later_one() {
    // R-895: two versions of the SPY bar of 2024-03-01, the second fetched 2099-01-01 (close 999).
    let e = setup("dry_run", true, None);
    e.mock.script(&[BARS_CALL, CASH, CASH]);
    let store = Store::open(&e.db).unwrap();
    let first = store.upsert_bars(&[bar_row(143)], at(2024)).unwrap();
    assert_eq!((first.inserted, first.restated), (1, 0));
    let later = store.upsert_bars(&[bar_row(999)], at(2099)).unwrap();
    assert_eq!((later.inserted, later.restated), (0, 1));
    drop(store);

    let out = propose(&e);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    let result = tool_result(&e);
    let rows = result.as_array().unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0]["date"], "2024-03-01");
    let close = rows[0]["close"].to_string();
    let close: Decimal = close.trim_matches('"').parse().unwrap();
    assert_eq!(close, Decimal::from(143));
    let high = rows[0]["high"].to_string();
    let high: Decimal = high.trim_matches('"').parse().unwrap();
    assert_eq!(high, Decimal::from(144));
    assert_eq!(e.mock.requests().len(), 3);
    let id = Store::open(&e.db).unwrap().bundles(None).unwrap()[0]
        .agent_id
        .clone();
    let lines = |seed: i64| format!("proposal {id} 2024-03-01 seed={seed} valid\n");
    assert_eq!(stdout(&out), format!("{}{}", lines(1), lines(2)));
}

#[test]
fn bars_tool_gives_an_empty_array_for_a_symbol_without_a_stored_bar() {
    // R-895 edge case (R-738): no bar of SPY is stored.
    let e = setup("dry_run", true, None);
    e.mock.script(&[BARS_CALL, CASH, CASH]);
    let out = propose(&e);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(tool_result(&e), serde_json::json!([]));
}

#[test]
fn bars_tool_with_only_a_later_version_gives_an_empty_array() {
    // R-895 edge case: the only version was fetched after `created_at`, so it is not used.
    let e = setup("dry_run", true, None);
    e.mock.script(&[BARS_CALL, CASH, CASH]);
    Store::open(&e.db)
        .unwrap()
        .upsert_bars(&[bar_row(999)], at(2099))
        .unwrap();
    let out = propose(&e);
    assert_eq!(out.status.code(), Some(0), "{}", stderr(&out));
    assert_eq!(tool_result(&e), serde_json::json!([]));
}
