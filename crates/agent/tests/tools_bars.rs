//! R-738: `execute` answers `bars` as of the bundle (S157-X09, S157-X10, S157-X11,
//! D-133, D-185, D-261, D-290; research-llm-agents-eval card; Arch 6.6 "The market view" and
//! "`execute`, as built by U08").

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, PriceBasis, Symbol};
use pt_core::view::{AdjBar, HistoryView, MemoryView};
use pt_data::view::StoreView;
use pt_store::db::Store;
use pt_store::market::BarRow;
use rust_decimal::Decimal;
use serde_json::Value;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";

/// Every value of these tests is a binary fraction, stored and written without rounding.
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

fn run(store: &Store, view: &dyn HistoryView, call: &ToolCall) -> String {
    let cfg: Config = parse(CONFIG).expect("the config parses");
    let allocatable = BTreeSet::new();
    let env = ToolEnv {
        store,
        cfg: &cfg,
        view,
        allocatable: &allocatable,
        session: day("2024-03-01"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    execute(call, &env)
}

fn bars_call(symbol: &str, sessions: u32) -> ToolCall {
    ToolCall::Bars {
        symbol: sym(symbol),
        sessions,
    }
}

/// One bar: `n` moves every price; the volume is `1000 * n`.
fn adj(date: &str, n: f64) -> AdjBar {
    AdjBar {
        date: day(date),
        open: 100.0 + n,
        high: 100.5 + n,
        low: 99.5 + n,
        close: 100.25 + n,
        volume: 1000.0 * n,
    }
}

/// (date, open, high, low, close, volume) of each bar of an answer, in answer order.
type BarTuple = (String, f64, f64, f64, f64, f64);

fn parsed_bars(answer: &str) -> Vec<BarTuple> {
    let value: Value = serde_json::from_str(answer).expect("the answer is JSON");
    let rows = value.as_array().expect("the answer is an array");
    rows.iter()
        .map(|row| {
            let keys: Vec<&str> = row
                .as_object()
                .expect("a bar is an object")
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(
                keys,
                vec!["close", "date", "high", "low", "open", "volume"],
                "{answer}"
            );
            let num = |k: &str| row[k].as_f64().expect("a number");
            (
                row["date"].as_str().expect("a date text").to_string(),
                num("open"),
                num("high"),
                num("low"),
                num("close"),
                num("volume"),
            )
        })
        .collect()
}

fn assert_bars(answer: &str, expected: &[(&str, f64)]) {
    let got = parsed_bars(answer);
    assert_eq!(
        got.iter().map(|b| b.0.as_str()).collect::<Vec<_>>(),
        expected.iter().map(|e| e.0).collect::<Vec<_>>(),
        "{answer}"
    );
    for (bar, (date, n)) in got.iter().zip(expected) {
        let want = adj(date, *n);
        for (name, a, b) in [
            ("open", bar.1, want.open),
            ("high", bar.2, want.high),
            ("low", bar.3, want.low),
            ("close", bar.4, want.close),
            ("volume", bar.5, want.volume),
        ] {
            assert!((a - b).abs() <= TOL, "{date} {name}: {a} vs {b}");
        }
    }
}

fn spy_view() -> MemoryView {
    let mut view = MemoryView::new();
    let spy = sym("SPY");
    for (date, n) in [
        ("2024-02-22", 1.0),
        ("2024-02-23", 2.0),
        ("2024-02-26", 3.0),
        ("2024-02-27", 4.0),
        ("2024-02-28", 5.0),
        ("2024-02-29", 6.0),
        ("2024-03-01", 7.0),
        ("2024-03-04", 8.0),
    ] {
        view.push_adj_bar(&spy, adj(date, n));
    }
    view
}

#[test]
fn bars_returns_the_five_latest_through_the_session_oldest_first() {
    let store = Store::open_in_memory().expect("a store");
    let answer = run(&store, &spy_view(), &bars_call("SPY", 5));
    assert_bars(
        &answer,
        &[
            ("2024-02-26", 3.0),
            ("2024-02-27", 4.0),
            ("2024-02-28", 5.0),
            ("2024-02-29", 6.0),
            ("2024-03-01", 7.0),
        ],
    );
}

#[test]
fn bars_does_not_return_a_bar_after_the_session() {
    let store = Store::open_in_memory().expect("a store");
    let answer = run(&store, &spy_view(), &bars_call("SPY", 1));
    assert_bars(&answer, &[("2024-03-01", 7.0)]);
}

#[test]
fn bars_of_a_symbol_the_view_does_not_hold_is_an_empty_array() {
    let store = Store::open_in_memory().expect("a store");
    assert_eq!(run(&store, &spy_view(), &bars_call("AAPL", 5)), "[]");
}

#[test]
fn bars_with_an_empty_view_is_an_empty_array_whatever_the_store_holds() {
    let store = Store::open_in_memory().expect("a store");
    store
        .upsert_bars(
            &[stored_bar("SPY", "2024-03-01", 100)],
            at("2024-03-01T22:00:00Z"),
        )
        .expect("bars stored");
    assert_eq!(run(&store, &MemoryView::new(), &bars_call("SPY", 5)), "[]");
}

fn stored_bar(symbol: &str, date: &str, close: i64) -> BarRow {
    let price = |d: Decimal| Price::new(d).expect("a price");
    BarRow {
        bar: Bar {
            symbol: sym(symbol),
            date: day(date),
            open: price(Decimal::new(close * 100 - 50, 2)),
            high: price(Decimal::new(close * 100 + 150, 2)),
            low: price(Decimal::new(close * 100 - 150, 2)),
            close: price(Decimal::new(close * 100, 2)),
            volume: 2000,
        },
        adjustment: Adjustment::All,
        feed: "sip".to_string(),
    }
}

fn store_view(store: &Store) -> StoreView {
    StoreView::load(
        store,
        &[sym("SPY")],
        "sip",
        PriceBasis::Adjusted,
        Some(at("2024-03-01T22:30:00Z")),
    )
    .expect("the view loads")
}

#[test]
fn three_stored_bars_return_three() {
    let store = Store::open_in_memory().expect("a store");
    let rows = [
        stored_bar("SPY", "2024-02-28", 101),
        stored_bar("SPY", "2024-02-29", 102),
        stored_bar("SPY", "2024-03-01", 103),
    ];
    store
        .upsert_bars(&rows, at("2024-03-01T22:00:00Z"))
        .expect("bars stored");
    let answer = run(&store, &store_view(&store), &bars_call("SPY", 5));
    let got = parsed_bars(&answer);
    assert_eq!(got.len(), 3, "{answer}");
    let dates: Vec<&str> = got.iter().map(|b| b.0.as_str()).collect();
    assert_eq!(dates, vec!["2024-02-28", "2024-02-29", "2024-03-01"]);
    let last = &got[2];
    for (name, a, b) in [
        ("open", last.1, 102.5),
        ("high", last.2, 104.5),
        ("low", last.3, 101.5),
        ("close", last.4, 103.0),
        ("volume", last.5, 2000.0),
    ] {
        assert!((a - b).abs() <= TOL, "{name}: {a} vs {b}");
    }
}

#[test]
fn a_version_fetched_after_created_at_is_not_used() {
    let store = Store::open_in_memory().expect("a store");
    store
        .upsert_bars(
            &[stored_bar("SPY", "2024-03-01", 103)],
            at("2024-03-01T22:00:00Z"),
        )
        .expect("the first version stored");
    store
        .upsert_bars(
            &[stored_bar("SPY", "2024-03-01", 90)],
            at("2024-03-01T23:00:00Z"),
        )
        .expect("the restated version stored");
    let answer = run(&store, &store_view(&store), &bars_call("SPY", 1));
    let got = parsed_bars(&answer);
    assert_eq!(got.len(), 1, "{answer}");
    assert!((got[0].4 - 103.0).abs() <= TOL, "{answer}");
}
