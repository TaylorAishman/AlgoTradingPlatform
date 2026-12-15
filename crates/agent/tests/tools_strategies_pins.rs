//! R-1022, R-1023: `execute` answers `strategy_signals` for any registry ID whatever
//! `agent.tools` holds, and `list_strategies` with one error object for an entry outside the
//! registry and no row for an entry `agent.tools` does not hold (D-337, D-140, D-275, D-235,
//! D-269; research-llm-agents-eval card).

use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::context::tool_context;
use pt_agent::error::AgentError;
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::{parse_call, ToolCall, ToolLimits};
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, PriceBasis, Symbol};
use pt_core::view::{HistoryView, MemoryView};
use pt_data::view::StoreView;
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_strategy::registry::build;
use rust_decimal::Decimal;
use serde_json::{json, Value};

const BASE: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n";

const THREE: [&str; 3] = ["tsmom-v1", "gpa-v1", "bh-volscaled-v1"];

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn sym(text: &str) -> Symbol {
    Symbol::new(text).expect("a symbol")
}

fn config(tools: &[&str]) -> Config {
    let list: Vec<String> = tools.iter().map(|t| format!("\"{t}\"")).collect();
    parse(&format!("{BASE}[agent]\ntools = [{}]\n", list.join(", "))).expect("the config parses")
}

fn stored_bar(symbol: &str, date: &str, close: i64) -> BarRow {
    let price = |d: Decimal| Price::new(d).expect("a price");
    BarRow {
        bar: Bar {
            symbol: sym(symbol),
            date: day(date),
            open: price(Decimal::new(close * 100, 2)),
            high: price(Decimal::new(close * 100 + 150, 2)),
            low: price(Decimal::new(close * 100 - 150, 2)),
            close: price(Decimal::new(close * 100, 2)),
            volume: 2000,
        },
        adjustment: Adjustment::All,
        feed: "sip".to_string(),
    }
}

/// The strategy store: four sessions, three bars each of SPY, TLT and BIL.
fn strategy_store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_sessions(&[
            day("2024-02-28"),
            day("2024-02-29"),
            day("2024-03-01"),
            day("2024-03-04"),
        ])
        .expect("sessions");
    let rows: Vec<BarRow> = ["SPY", "TLT", "BIL"]
        .iter()
        .flat_map(|s| {
            [
                ("2024-02-28", 100),
                ("2024-02-29", 101),
                ("2024-03-01", 102),
            ]
            .map(|(d, c)| stored_bar(s, d, c))
        })
        .collect();
    store
        .upsert_bars(&rows, at("2024-03-01T22:00:00Z"))
        .expect("bars stored");
    store
}

fn store_view(store: &Store, cfg: &Config) -> StoreView {
    let symbols = [sym("SPY"), sym("TLT"), sym("AAPL"), sym("BIL")];
    assert_eq!(cfg.strategy.risk_free_symbol, "BIL");
    StoreView::load(
        store,
        &symbols,
        "sip",
        PriceBasis::Adjusted,
        Some(at("2024-03-01T22:30:00Z")),
    )
    .expect("the view loads")
}

fn run(
    store: &Store,
    cfg: &Config,
    view: &dyn HistoryView,
    allocatable: &[&str],
    call: &ToolCall,
) -> String {
    let allocatable: BTreeSet<String> = allocatable.iter().map(|a| a.to_string()).collect();
    let env = ToolEnv {
        store,
        cfg,
        view,
        allocatable: &allocatable,
        session: day("2024-03-01"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    execute(call, &env)
}

fn signals(id: &str) -> ToolCall {
    ToolCall::StrategySignals { id: id.to_string() }
}

fn error_answer(text: &str) -> String {
    format!("{{\"error\":\"strategy error: unknown strategy \\\"{text}\\\"\"}}")
}

#[test]
fn strategy_signals_of_a_registry_id_outside_agent_tools_are_answered() {
    // R-1022 (1): sma10-v1 is in registry::IDS and not in agent.tools; parse_call is the gate.
    let store = strategy_store();
    let cfg = config(&THREE);
    let view = store_view(&store, &cfg);
    let answer = run(&store, &cfg, &view, &[], &signals("sma10-v1"));
    assert_eq!(
        answer,
        r#"{"asof":"2024-03-01","ineligible":{"SPY":"insufficient_history","TLT":"insufficient_history"},"signals":{}}"#
    );
    let ctx = tool_context(&cfg, Arc::new(store.calendar().expect("a calendar")))
        .expect("the context maps");
    // The symbols `execute` passes: the configured universe in config order.
    let universe: Vec<Symbol> = cfg.universe.iter().map(|i| sym(&i.symbol)).collect();
    assert_eq!(universe, vec![sym("SPY"), sym("TLT"), sym("AAPL")]);
    let set = build("sma10-v1", &ctx)
        .expect("sma10 builds")
        .signals(&universe, day("2024-03-01"), &view)
        .expect("sma10 signals");
    assert_eq!(set.asof, day("2024-03-01"));
    let reasons = BTreeMap::from([
        (sym("SPY"), "insufficient_history".to_string()),
        (sym("TLT"), "insufficient_history".to_string()),
    ]);
    assert_eq!(set.ineligible, reasons);
    assert!(set.signals.is_empty());

    let tools: Vec<String> = THREE.iter().map(|t| t.to_string()).collect();
    let symbols = BTreeSet::from([sym("SPY"), sym("TLT"), sym("AAPL")]);
    let stocks = BTreeSet::from([sym("AAPL")]);
    let limits = ToolLimits {
        tools: &tools,
        symbols: &symbols,
        stocks: &stocks,
    };
    assert_eq!(
        parse_call("strategy_signals", r#"{"id":"sma10-v1"}"#, &limits),
        Err(AgentError::Tool(
            "id is not a configured strategy tool".to_string()
        ))
    );
}

#[test]
fn strategy_signals_of_the_benchmark_hold_the_etfs_and_not_the_stock() {
    // R-1022 (2)
    let store = strategy_store();
    let cfg = config(&THREE);
    let view = store_view(&store, &cfg);
    let answer = run(&store, &cfg, &view, &[], &signals("bh-volscaled-v1"));
    assert_eq!(
        answer,
        r#"{"asof":"2024-03-01","ineligible":{},"signals":{"SPY":1.0,"TLT":1.0}}"#
    );
}

#[test]
fn strategy_signals_on_a_store_without_a_session_return_one_store_error() {
    // R-1022 (3)
    let store = Store::open_in_memory().expect("a store");
    let cfg = config(&THREE);
    let answer = run(
        &store,
        &cfg,
        &MemoryView::default(),
        &[],
        &signals("bh-volscaled-v1"),
    );
    let value: Value = serde_json::from_str(&answer).expect("JSON");
    let object = value.as_object().expect("an object");
    assert_eq!(object.keys().collect::<Vec<_>>(), vec!["error"], "{answer}");
    let text = object["error"].as_str().expect("a text");
    assert!(text.starts_with("store error: "), "{answer}");
}

#[test]
fn list_strategies_with_an_unknown_entry_returns_the_first_in_byte_order() {
    // R-1023 (1)
    let store = strategy_store();
    let cfg = config(&["tsmom-v1", "nope-v1", "aaa-unknown"]);
    let view = store_view(&store, &cfg);
    let answer = run(&store, &cfg, &view, &[], &ToolCall::ListStrategies);
    assert_eq!(answer, error_answer("aaa-unknown"));
}

#[test]
fn list_strategies_writes_no_row_when_an_entry_is_unknown() {
    // R-1023 (2)
    let store = strategy_store();
    let cfg = config(&["zzz-unknown", "bh-volscaled-v1"]);
    let view = store_view(&store, &cfg);
    let answer = run(&store, &cfg, &view, &[], &ToolCall::ListStrategies);
    assert_eq!(answer, error_answer("zzz-unknown"));
    assert!(!answer.contains("bh-volscaled-v1"), "{answer}");
}

#[test]
fn list_strategies_lists_no_allocatable_entry_that_agent_tools_lacks() {
    // R-1023 (3)
    let store = strategy_store();
    let cfg = config(&THREE);
    let view = store_view(&store, &cfg);
    let answer = run(&store, &cfg, &view, &["erc-v1"], &ToolCall::ListStrategies);
    let value: Value = serde_json::from_str(&answer).expect("JSON");
    let rows = value.as_array().expect("an array");
    let ids: Vec<&Value> = rows.iter().map(|r| &r["id"]).collect();
    assert_eq!(
        ids,
        vec![
            &json!("bh-volscaled-v1"),
            &json!("gpa-v1"),
            &json!("tsmom-v1")
        ],
        "{answer}"
    );
    let flags: Vec<&Value> = rows.iter().map(|r| &r["allocatable"]).collect();
    assert_eq!(flags, vec![&json!(false); 3], "{answer}");
    assert!(!answer.contains("erc-v1"), "{answer}");
}

#[test]
fn list_strategies_reads_neither_the_store_nor_the_view() {
    // R-1023 (4)
    let cfg = config(&THREE);
    let empty = run(
        &Store::open_in_memory().expect("a store"),
        &cfg,
        &MemoryView::default(),
        &["bh-volscaled-v1"],
        &ToolCall::ListStrategies,
    );
    let store = strategy_store();
    let view = store_view(&store, &cfg);
    let full = run(
        &store,
        &cfg,
        &view,
        &["bh-volscaled-v1"],
        &ToolCall::ListStrategies,
    );
    assert_eq!(empty, full);
    let value: Value = serde_json::from_str(&empty).expect("JSON");
    assert_eq!(value.as_array().map(Vec::len), Some(3), "{empty}");
    assert_eq!(value[0]["allocatable"], json!(true), "{empty}");
}
