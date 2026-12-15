//! R-1021: `execute` writes every number of a `bars` or a `features` answer as `serde_json`
//! writes an `f64`, `null` when it is not finite, with the keys of a row in byte order
//! (D-337, D-185; research-llm-agents-eval card).

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, PriceBasis, Symbol};
use pt_core::view::{AdjBar, FeatureName, HistoryView, MemoryView};
use pt_data::view::StoreView;
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::market::BarRow;
use pt_store::pit::NewFeature;
use rust_decimal::Decimal;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";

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

fn bars_call() -> ToolCall {
    ToolCall::Bars {
        symbol: sym("SPY"),
        sessions: 5,
    }
}

fn adj(date: &str, ohlcv: [f64; 5]) -> AdjBar {
    AdjBar {
        date: day(date),
        open: ohlcv[0],
        high: ohlcv[1],
        low: ohlcv[2],
        close: ohlcv[3],
        volume: ohlcv[4],
    }
}

#[test]
fn bars_of_a_memory_view_write_f64_text_and_null_for_a_value_that_is_not_finite() {
    let mut view = MemoryView::new();
    let spy = sym("SPY");
    view.push_adj_bar(&spy, adj("2024-02-29", [100.0, 3.5, 0.1, 1000.0, 1000.0]));
    view.push_adj_bar(
        &spy,
        adj(
            "2024-03-01",
            [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, 1e21, 1234567.5],
        ),
    );
    let store = Store::open_in_memory().expect("a store");
    assert_eq!(
        run(&store, &view, &bars_call()),
        "[{\"close\":1000.0,\"date\":\"2024-02-29\",\"high\":3.5,\"low\":0.1,\"open\":100.0,\"volume\":1000.0},\
{\"close\":1e+21,\"date\":\"2024-03-01\",\"high\":null,\"low\":null,\"open\":null,\"volume\":1234567.5}]"
    );
}

#[test]
fn bars_of_a_store_view_write_decimals_as_f64_text() {
    let store = Store::open_in_memory().expect("a store");
    let price = |cents: i64| Price::new(Decimal::new(cents, 2)).expect("a price");
    let row = BarRow {
        bar: Bar {
            symbol: sym("SPY"),
            date: day("2024-03-01"),
            open: price(350),
            high: price(500),
            low: price(200),
            close: price(350),
            volume: 2000,
        },
        adjustment: Adjustment::All,
        feed: "sip".to_string(),
    };
    store
        .upsert_bars(&[row], at("2024-03-01T22:00:00Z"))
        .expect("bars stored");
    let view = StoreView::load(
        &store,
        &[sym("SPY")],
        "sip",
        PriceBasis::Adjusted,
        Some(at("2024-03-01T22:30:00Z")),
    )
    .expect("the view loads");
    assert_eq!(
        run(&store, &view, &bars_call()),
        "[{\"close\":3.5,\"date\":\"2024-03-01\",\"high\":5.0,\"low\":2.0,\"open\":3.5,\"volume\":2000.0}]"
    );
}

fn gpa_row<'a>(period: &'a str, value: f64, when: &'a str) -> NewFeature<'a> {
    NewFeature {
        entity: "AAPL",
        name: "gpa",
        version: 1,
        period,
        value,
        available_at: at(when),
        computed_at: at(when),
        inputs_sha256: when,
    }
}

#[test]
fn features_write_f64_text_in_plain_and_exponent_form_with_keys_in_byte_order() {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_features(&[
            gpa_row("2019", 3.5, "2024-02-01T10:00:00Z"),
            gpa_row("2020", 1000.0, "2024-02-02T10:00:00Z"),
            gpa_row("2021", 0.1, "2024-02-03T10:00:00Z"),
            gpa_row("2022", 1e21, "2024-02-04T10:00:00Z"),
            gpa_row("2023", -2.0, "2024-02-05T10:00:00Z"),
            gpa_row("2024", 1e-7, "2024-02-06T10:00:00Z"),
        ])
        .expect("features stored");
    let call = ToolCall::Features {
        symbol: sym("AAPL"),
        name: FeatureName::new("gpa").expect("a feature name"),
    };
    assert_eq!(
        run(&store, &MemoryView::new(), &call),
        "[{\"available_at\":\"2024-02-01T10:00:00Z\",\"period\":\"2019\",\"value\":3.5},\
{\"available_at\":\"2024-02-02T10:00:00Z\",\"period\":\"2020\",\"value\":1000.0},\
{\"available_at\":\"2024-02-03T10:00:00Z\",\"period\":\"2021\",\"value\":0.1},\
{\"available_at\":\"2024-02-04T10:00:00Z\",\"period\":\"2022\",\"value\":1e+21},\
{\"available_at\":\"2024-02-05T10:00:00Z\",\"period\":\"2023\",\"value\":-2.0},\
{\"available_at\":\"2024-02-06T10:00:00Z\",\"period\":\"2024\",\"value\":1e-7}]"
    );
}

#[test]
fn the_store_refuses_a_feature_that_is_not_finite_so_no_value_is_null() {
    let store = Store::open_in_memory().expect("a store");
    let refused = store.put_features(&[gpa_row("2024", f64::NAN, "2024-02-06T10:00:00Z")]);
    assert!(
        matches!(refused, Err(StoreError::Invalid(_))),
        "{refused:?}"
    );
    let call = ToolCall::Features {
        symbol: sym("AAPL"),
        name: FeatureName::new("gpa").expect("a feature name"),
    };
    assert_eq!(run(&store, &MemoryView::new(), &call), "[]");
}
