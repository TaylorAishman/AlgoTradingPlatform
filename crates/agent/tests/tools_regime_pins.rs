//! R-1027: `execute` answers a `regime` call whose returns `bocpd` refuses with an error object,
//! and writes the keys of a summary in byte order (D-337, D-152; research-signals-portfolio
//! card; Arch 6.6 "Tool results, exact", row `regime`).

use std::collections::BTreeSet;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_store::db::Store;
use serde_json::Value;

/// The base config of the tool fixture.
const BASE: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";

/// R-1027 states each figure to 10 decimals, so 1e-9 (the tool fixture).
const TOL: f64 = 1e-9;
/// The error text a refused return gives, as measured; only its prefix is the interface.
const ERROR_PREFIX: &str = "invalid input: ";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn spy() -> Symbol {
    Symbol::new("SPY").expect("a symbol")
}

/// Closes (2024-01-01, 61, 100.0, alternating 0.01): the last close is on 2024-03-01.
fn closes() -> Vec<(NaiveDate, f64)> {
    (0..61)
        .scan(100.0, |close, i| {
            if i > 0 {
                *close *= 1.0 + if i % 2 == 1 { 0.01 } else { -0.01 };
            }
            Some((day("2024-01-01") + Duration::days(i), *close))
        })
        .collect()
}

/// `series` with the close of `date` replaced by 0.0.
fn with_zero(series: Vec<(NaiveDate, f64)>, date: &str) -> Vec<(NaiveDate, f64)> {
    series
        .into_iter()
        .map(|(d, close)| if d == day(date) { (d, 0.0) } else { (d, close) })
        .collect()
}

fn run(series: &[(NaiveDate, f64)]) -> String {
    let cfg: Config = parse(BASE).expect("the config parses");
    let mut view = MemoryView::new();
    series
        .iter()
        .for_each(|(date, close)| view.push_adj_close(&spy(), *date, *close));
    let store = Store::open_in_memory().expect("a store");
    let allocatable = BTreeSet::new();
    let env = ToolEnv {
        store: &store,
        cfg: &cfg,
        view: &view,
        allocatable: &allocatable,
        session: day("2024-03-01"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    execute(&ToolCall::Regime { symbol: spy() }, &env)
}

fn assert_figure(value: &Value, key: &str, want: f64) {
    let got = value[key].as_f64().expect("a number");
    assert!((got - want).abs() <= TOL, "{key}: {got} vs {want}: {value}");
}

// R-1027 (1)
#[test]
fn a_zero_close_that_is_not_the_last_gives_the_invalid_input_error_object() {
    let text = run(&with_zero(closes(), "2024-01-31"));
    let value: Value = serde_json::from_str(&text).expect("the answer is JSON");
    let object = value.as_object().expect("an object");
    assert_eq!(object.keys().collect::<Vec<_>>(), vec!["error"], "{text}");
    let message = object["error"].as_str().expect("a text");
    assert!(message.starts_with(ERROR_PREFIX), "{text}");
    assert!(message.len() > ERROR_PREFIX.len(), "{text}");
}

// R-1027 (2)
#[test]
fn a_zero_close_as_the_last_close_gives_a_summary_of_60_returns() {
    let text = run(&with_zero(closes(), "2024-03-01"));
    let value: Value = serde_json::from_str(&text).expect("the answer is JSON");
    let object = value.as_object().expect("an object");
    let keys: Vec<&str> = object.keys().map(|k| k.as_str()).collect();
    assert_eq!(
        keys,
        [
            "expected_run_length",
            "map_run_length",
            "n",
            "p_run_under_5",
            "predictive_vol"
        ],
        "{text}"
    );
    assert!(text.contains("\"n\":60,"), "{text}");
}

// R-1027 (3)
#[test]
fn the_summary_keys_are_in_byte_order_with_counts_without_a_fraction_part() {
    let text = run(&closes());
    let value: Value = serde_json::from_str(&text).expect("the answer is JSON");
    assert_eq!(value.as_object().expect("an object").len(), 5, "{text}");
    let keys = [
        "\"expected_run_length\":",
        "\"map_run_length\":",
        "\"n\":",
        "\"p_run_under_5\":",
        "\"predictive_vol\":",
    ];
    let positions: Vec<usize> = keys
        .iter()
        .map(|key| text.find(key).unwrap_or_else(|| panic!("{key} in {text}")))
        .collect();
    assert!(text.starts_with("{\"expected_run_length\":"), "{text}");
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "{text}");
    assert!(text.contains("\"map_run_length\":60,"), "{text}");
    assert!(text.contains("\"n\":60,"), "{text}");
    assert_figure(&value, "expected_run_length", 56.8830572138);
    assert_figure(&value, "p_run_under_5", 0.0146802365);
    assert_figure(&value, "predictive_vol", 0.1623668014);
}
