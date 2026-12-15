//! R-738: `execute` answers `features` as of the bundle (S157-X09, S157-X10, S157-X11,
//! D-133, D-185, D-261, D-290; research-llm-agents-eval card; Arch 6.6 "The market view" and
//! "`execute`, as built by U08").

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, HistoryView, MemoryView};
use pt_store::db::Store;
use pt_store::pit::NewFeature;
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

fn features_call(symbol: &str, name: &str) -> ToolCall {
    ToolCall::Features {
        symbol: sym(symbol),
        name: FeatureName::new(name).expect("a feature name"),
    }
}

fn feature<'a>(
    name: &'a str,
    period: &'a str,
    value: f64,
    times: (&'a str, &'a str),
) -> NewFeature<'a> {
    NewFeature {
        entity: "AAPL",
        name,
        version: 1,
        period,
        value,
        available_at: at(times.0),
        computed_at: at(times.1),
        inputs_sha256: times.1,
    }
}

fn feature_store(rows: &[NewFeature]) -> Store {
    let store = Store::open_in_memory().expect("a store");
    store.put_features(rows).expect("features stored");
    store
}

/// (available_at, period, value) of each row of an answer, in answer order.
fn parsed_features(answer: &str) -> Vec<(String, String, f64)> {
    let value: Value = serde_json::from_str(answer).expect("the answer is JSON");
    value
        .as_array()
        .expect("the answer is an array")
        .iter()
        .map(|row| {
            let keys: Vec<&str> = row
                .as_object()
                .expect("a row is an object")
                .keys()
                .map(String::as_str)
                .collect();
            assert_eq!(keys, vec!["available_at", "period", "value"], "{answer}");
            (
                row["available_at"].as_str().expect("text").to_string(),
                row["period"].as_str().expect("text").to_string(),
                row["value"].as_f64().expect("a number"),
            )
        })
        .collect()
}

fn assert_features(answer: &str, expected: &[(&str, &str, f64)]) {
    let got = parsed_features(answer);
    assert_eq!(
        got.iter()
            .map(|r| (r.0.as_str(), r.1.as_str()))
            .collect::<Vec<_>>(),
        expected.iter().map(|e| (e.0, e.1)).collect::<Vec<_>>(),
        "{answer}"
    );
    for (row, want) in got.iter().zip(expected) {
        assert!((row.2 - want.2).abs() <= TOL, "{}: {}", want.1, row.2);
    }
}

fn gpa_store() -> Store {
    feature_store(&[
        feature(
            "gpa",
            "2023",
            3.25,
            ("2024-02-28T10:00:00Z", "2024-02-28T10:05:00Z"),
        ),
        feature(
            "gpa",
            "2022",
            3.5,
            ("2024-02-20T14:00:00Z", "2024-02-20T14:05:00Z"),
        ),
        // Available at the cut: not before it.
        feature(
            "gpa",
            "2024",
            9.0,
            ("2024-03-01T21:00:00Z", "2024-03-01T21:05:00Z"),
        ),
        // Computed after created_at: not known to the bundle.
        feature(
            "gpa",
            "2021",
            8.0,
            ("2024-02-29T10:00:00Z", "2024-03-01T23:00:00Z"),
        ),
        feature(
            "sim_cosine",
            "2023",
            0.75,
            ("2024-02-28T10:00:00Z", "2024-02-28T10:05:00Z"),
        ),
    ])
}

#[test]
fn features_returns_rows_available_before_the_cut_and_computed_by_created_at_oldest_first() {
    let answer = run(
        &gpa_store(),
        &MemoryView::new(),
        &features_call("AAPL", "gpa"),
    );
    assert_features(
        &answer,
        &[
            ("2024-02-20T14:00:00Z", "2022", 3.5),
            ("2024-02-28T10:00:00Z", "2023", 3.25),
        ],
    );
}

#[test]
fn features_of_a_name_with_no_row_is_an_empty_array() {
    let answer = run(
        &gpa_store(),
        &MemoryView::new(),
        &features_call("AAPL", "sestm_score"),
    );
    assert_eq!(answer, "[]");
}

#[test]
fn features_of_a_symbol_with_no_row_is_an_empty_array() {
    let answer = run(
        &gpa_store(),
        &MemoryView::new(),
        &features_call("SPY", "gpa"),
    );
    assert_eq!(answer, "[]");
}

#[test]
fn features_reads_the_store_and_not_the_view() {
    let mut view = MemoryView::new();
    view.push_feature(
        &sym("AAPL"),
        &FeatureName::new("gpa").expect("a name"),
        pt_core::view::FeaturePoint {
            value: 5.0,
            period: "2023".to_string(),
            available_at: at("2024-02-28T10:00:00Z"),
        },
    );
    let store = Store::open_in_memory().expect("a store");
    assert_eq!(run(&store, &view, &features_call("AAPL", "gpa")), "[]");
}

#[test]
fn the_period_of_a_features_row_is_cleaned() {
    let store = feature_store(&[feature(
        "gpa",
        "2023\u{7}-12-30",
        3.5,
        ("2024-02-20T14:00:00Z", "2024-02-20T14:05:00Z"),
    )]);
    let answer = run(&store, &MemoryView::new(), &features_call("AAPL", "gpa"));
    assert_features(&answer, &[("2024-02-20T14:00:00Z", "2023-12-30", 3.5)]);
}

#[test]
fn a_long_period_is_cut_to_max_text_chars() {
    let long = "9".repeat(500);
    let store = feature_store(&[feature(
        "gpa",
        &long,
        3.5,
        ("2024-02-20T14:00:00Z", "2024-02-20T14:05:00Z"),
    )]);
    let answer = run(&store, &MemoryView::new(), &features_call("AAPL", "gpa"));
    let rows: BTreeMap<String, String> = parsed_features(&answer)
        .into_iter()
        .map(|r| (r.0, r.1))
        .collect();
    assert_eq!(
        rows,
        BTreeMap::from([("2024-02-20T14:00:00Z".to_string(), "9".repeat(400))])
    );
}
