//! R-739: `execute` answers `strategy_signals` and `list_strategies` as of the bundle (S157-X09,
//! S157-F02, D-140, D-185; research-llm-agents-eval card; Arch 6.6 "The market view").

use std::collections::BTreeSet;
use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::context::tool_context;
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, PriceBasis, Symbol};
use pt_data::view::StoreView;
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_strategy::registry::build;
use rust_decimal::Decimal;
use serde_json::{json, Value};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\", \"gpa-v1\", \"bh-volscaled-v1\"]\n";

/// Signals are the literal 1.0 of the benchmark: no rounding is added by the JSON text.
const TOL: f64 = 1e-12;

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

fn stored_bar(symbol: &str, date: &str, close: i64) -> BarRow {
    let price = |d: Decimal| Price::new(d).expect("a price");
    BarRow {
        bar: Bar {
            symbol: sym(symbol),
            date: day(date),
            open: price(Decimal::new(close * 100, 2)),
            high: price(Decimal::new(close * 100 + 100, 2)),
            low: price(Decimal::new(close * 100 - 100, 2)),
            close: price(Decimal::new(close * 100, 2)),
            volume: 2000,
        },
        adjustment: Adjustment::All,
        feed: "sip".to_string(),
    }
}

/// A calendar of four sessions; SPY priced on three of them and a bar after the session, TLT
/// priced on 2024-02-29 and, in a version fetched after `created_at`, on 2024-03-01.
fn store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_sessions(&[
            day("2024-02-28"),
            day("2024-02-29"),
            day("2024-03-01"),
            day("2024-03-04"),
        ])
        .expect("sessions");
    let early = at("2024-03-01T22:00:00Z");
    let spy = [
        ("2024-02-28", 100),
        ("2024-02-29", 101),
        ("2024-03-01", 102),
    ];
    let rows: Vec<BarRow> = spy.iter().map(|(d, c)| stored_bar("SPY", d, *c)).collect();
    store.upsert_bars(&rows, early).expect("SPY stored");
    let bil: Vec<BarRow> = spy.iter().map(|(d, c)| stored_bar("BIL", d, *c)).collect();
    store.upsert_bars(&bil, early).expect("BIL stored");
    store
        .upsert_bars(&[stored_bar("TLT", "2024-02-29", 90)], early)
        .expect("TLT stored");
    store
        .upsert_bars(&[stored_bar("SPY", "2024-03-04", 150)], early)
        .expect("a bar after the session stored");
    store
        .upsert_bars(
            &[stored_bar("TLT", "2024-03-01", 91)],
            at("2024-03-01T23:00:00Z"),
        )
        .expect("a late version stored");
    store
}

fn config() -> Config {
    parse(CONFIG).expect("the config parses")
}

fn view(store: &Store, cfg: &Config) -> StoreView {
    let mut symbols: Vec<Symbol> = cfg.universe.iter().map(|i| sym(&i.symbol)).collect();
    symbols.push(sym(&cfg.strategy.risk_free_symbol));
    StoreView::load(
        store,
        &symbols,
        "sip",
        PriceBasis::Adjusted,
        Some(at("2024-03-01T22:30:00Z")),
    )
    .expect("the view loads")
}

fn run_on(store: &Store, session: &str, call: &ToolCall) -> String {
    let cfg = config();
    let view = view(store, &cfg);
    let allocatable = BTreeSet::from(["bh-volscaled-v1".to_string()]);
    let env = ToolEnv {
        store,
        cfg: &cfg,
        view: &view,
        allocatable: &allocatable,
        session: day(session),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    execute(call, &env)
}

fn signals_call(id: &str) -> ToolCall {
    ToolCall::StrategySignals { id: id.to_string() }
}

fn parsed(answer: &str) -> Value {
    serde_json::from_str(answer).expect("the answer is JSON")
}

fn assert_signals(answer: &str, expected: &[(&str, f64)]) {
    let value = parsed(answer);
    let got = value["signals"].as_object().expect("signals is an object");
    let names: Vec<&str> = got.keys().map(String::as_str).collect();
    assert_eq!(names, expected.iter().map(|e| e.0).collect::<Vec<_>>());
    for (name, want) in expected {
        let have = got[*name].as_f64().expect("a number");
        assert!((have - want).abs() <= TOL, "{name}: {have} vs {want}");
    }
}

#[test]
fn strategy_signals_of_the_benchmark_are_as_of_the_bundle() {
    let answer = run_on(&store(), "2024-03-01", &signals_call("bh-volscaled-v1"));
    let value = parsed(&answer);
    let keys: Vec<&str> = value
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, vec!["asof", "ineligible", "signals"], "{answer}");
    assert_eq!(value["asof"], json!("2024-03-01"));
    // The bar of 2024-03-04 and the version of TLT fetched after created_at change nothing;
    // AAPL is a stock, so an ETF strategy sees neither a signal nor a reason for it.
    assert_signals(&answer, &[("SPY", 1.0)]);
    assert_eq!(
        value["ineligible"],
        json!({ "TLT": "no_price" }),
        "{answer}"
    );
}

#[test]
fn strategy_signals_of_tsmom_equal_the_registry_strategy_on_the_view() {
    let store = store();
    let cfg = config();
    let ctx = tool_context(&cfg, Arc::new(store.calendar().expect("a calendar")))
        .expect("the context maps");
    let universe = [sym("SPY"), sym("TLT")];
    let set = build("tsmom-v1", &ctx)
        .expect("tsmom builds")
        .signals(&universe, day("2024-03-01"), &view(&store, &cfg))
        .expect("tsmom signals");
    let want = json!({
        "asof": set.asof.to_string(),
        "ineligible": set.ineligible.iter().map(|(s, r)| (s.to_string(), json!(r)))
            .collect::<serde_json::Map<String, Value>>(),
        "signals": set.signals.iter().map(|(s, v)| (s.to_string(), json!(v)))
            .collect::<serde_json::Map<String, Value>>(),
    });
    let answer = run_on(&store, "2024-03-01", &signals_call("tsmom-v1"));
    assert_eq!(parsed(&answer), want, "{answer}");
    assert_eq!(
        want["ineligible"].as_object().map(|o| o.len()),
        Some(2),
        "two bars are too little history for both ETFs"
    );
}

#[test]
fn strategy_signals_on_a_day_that_is_no_session_returns_the_strategy_error() {
    let answer = run_on(&store(), "2024-03-02", &signals_call("bh-volscaled-v1"));
    assert_eq!(
        parsed(&answer),
        json!({"error": "strategy error: 2024-03-02 is not a trading session"}),
        "{answer}"
    );
}

#[test]
fn strategy_signals_of_an_unknown_id_returns_an_error() {
    let answer = run_on(&store(), "2024-03-01", &signals_call("nope-v1"));
    assert_eq!(
        parsed(&answer),
        json!({"error": "strategy error: invalid strategy input: unknown strategy \"nope-v1\""}),
        "{answer}"
    );
}

#[test]
fn list_strategies_returns_the_configured_tools_ordered_by_id() {
    let answer = run_on(&store(), "2024-03-01", &ToolCall::ListStrategies);
    let value = parsed(&answer);
    let rows = value.as_array().expect("an array");
    let ids: Vec<&str> = rows
        .iter()
        .map(|r| r["id"].as_str().expect("an id"))
        .collect();
    assert_eq!(
        ids,
        vec!["bh-volscaled-v1", "gpa-v1", "tsmom-v1"],
        "{answer}"
    );
    let allocatable: Vec<&Value> = rows.iter().map(|r| &r["allocatable"]).collect();
    assert_eq!(
        allocatable,
        vec![&json!(true), &json!(false), &json!(false)]
    );
    for row in rows {
        let keys: Vec<&str> = row
            .as_object()
            .expect("an object")
            .keys()
            .map(String::as_str)
            .collect();
        assert_eq!(keys, vec!["allocatable", "id", "kind"], "{answer}");
    }
    // The kind is the universe kind of the registry table (Revision 21 A4).
    let kinds: Vec<&Value> = rows.iter().map(|r| &r["kind"]).collect();
    assert_eq!(
        kinds,
        vec![&json!("etf"), &json!("stock"), &json!("etf")],
        "{answer}"
    );
}
