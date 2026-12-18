//! R-1099 and R-1100: `load_inputs` lists in `prices` a bar version fetched before `created_at`
//! plus one second and none fetched at or after it; `known_by` is public (D-386, D-381, D-382,
//! S65-X01; Arch 6.9 "Knowledge bound, exact"). Each case has its own `Store::open_in_memory()`.

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use pt_agent::bundle::{build, BundleInputs};
use pt_agent::error::AgentError;
use pt_agent::store_view::{known_by, load_inputs};
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::db::Store;
use pt_store::market::BarRow;
use rust_decimal::Decimal;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\nprice_sessions = 3\n";
const AGENT_ID: &str = "agent-0123456789abcdef";
const CREATED: &str = "2024-03-01T22:30:00Z";
/// R-1099 states the close tolerance: 1e-9.
const TOL: f64 = 1e-9;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn config() -> Config {
    parse(CONFIG).expect("the config parses")
}

/// An `Adjustment::All` SPY bar of feed `sip` whose prices are `close` and whose volume is 1.
fn spy_bar(date: &str, close: &str) -> BarRow {
    let price = Price::new(close.parse::<Decimal>().expect("a decimal")).expect("a price");
    BarRow {
        bar: Bar {
            symbol: Symbol::new("SPY").expect("a symbol"),
            date: day(date),
            open: price,
            high: price,
            low: price,
            close: price,
            volume: 1,
        },
        adjustment: Adjustment::All,
        feed: "sip".to_string(),
    }
}

fn put(store: &Store, bar: (&str, &str), fetched: &str) {
    store
        .upsert_bars(&[spy_bar(bar.0, bar.1)], at(fetched))
        .expect("bar stored");
}

/// "The early bars": 2024-02-28 (500), 2024-02-29 (501), 2024-03-01 (505) fetched 22:00:00Z.
fn early_store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    put(&store, ("2024-02-28", "500"), "2024-03-01T22:00:00Z");
    put(&store, ("2024-02-29", "501"), "2024-03-01T22:00:00Z");
    put(&store, ("2024-03-01", "505"), "2024-03-01T22:00:00Z");
    store
}

/// A store of the two early bars of 2024-02-28 and 2024-02-29 only.
fn two_early_store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    put(&store, ("2024-02-28", "500"), "2024-03-01T22:00:00Z");
    put(&store, ("2024-02-29", "501"), "2024-03-01T22:00:00Z");
    store
}

fn load_at(store: &Store, created_at: &str) -> BundleInputs {
    let empty: BTreeSet<String> = BTreeSet::new();
    load_inputs(
        store,
        &config(),
        AGENT_ID,
        &empty,
        day("2024-03-01"),
        at(created_at),
    )
    .expect("load_inputs succeeds")
}

/// Asserts the rows of `prices` are all SPY rows equal to the (date, close) pairs.
fn assert_spy_rows(inputs: &BundleInputs, expected: &[(&str, f64)]) {
    assert!(
        inputs.prices.iter().all(|row| row.symbol == "SPY"),
        "TLT has no bar and no row: {:?}",
        inputs.prices
    );
    let dates: Vec<NaiveDate> = inputs.prices.iter().map(|row| row.date).collect();
    let want: Vec<NaiveDate> = expected.iter().map(|(d, _)| day(d)).collect();
    assert_eq!(dates, want);
    for (row, (date, close)) in inputs.prices.iter().zip(expected) {
        assert!(
            (row.close - close).abs() <= TOL,
            "close of {date}: {} is not {close}",
            row.close
        );
    }
}

const THREE_NEW: [(&str, f64); 3] = [
    ("2024-02-28", 500.0),
    ("2024-02-29", 501.0),
    ("2024-03-01", 510.5),
];
const THREE_OLD: [(&str, f64); 3] = [
    ("2024-02-28", 500.0),
    ("2024-02-29", 501.0),
    ("2024-03-01", 505.0),
];

// R-1099 (1): a restated version fetched at created_at + 0.5 s replaces the early one.
#[test]
fn restated_version_fetched_half_a_second_after_created_at_is_listed() {
    let store = early_store();
    put(&store, ("2024-03-01", "510.5"), "2024-03-01T22:30:00.5Z");
    assert_spy_rows(&load_at(&store, CREATED), &THREE_NEW);
}

// R-1099 (1): the last nanosecond of the second is read.
#[test]
fn restated_version_fetched_in_the_last_nanosecond_is_listed() {
    let store = early_store();
    put(
        &store,
        ("2024-03-01", "510.5"),
        "2024-03-01T22:30:00.999999999Z",
    );
    assert_spy_rows(&load_at(&store, CREATED), &THREE_NEW);
}

// R-1099 (1): a version fetched at created_at + 1 s is not read; the early close stays.
#[test]
fn restated_version_fetched_exactly_one_second_after_created_at_is_not_listed() {
    let store = early_store();
    put(&store, ("2024-03-01", "510.5"), "2024-03-01T22:30:01Z");
    assert_spy_rows(&load_at(&store, CREATED), &THREE_OLD);
}

// R-1099 (2): the only version of a date, fetched inside the second, gives a row.
#[test]
fn only_version_fetched_inside_the_second_gives_a_row() {
    let store = two_early_store();
    put(&store, ("2024-03-01", "510.5"), "2024-03-01T22:30:00.5Z");
    assert_spy_rows(&load_at(&store, CREATED), &THREE_NEW);
}

// R-1099 (2): the only version fetched at created_at + 1 s gives no row for its date.
#[test]
fn only_version_fetched_one_second_after_created_at_gives_no_row() {
    let store = two_early_store();
    put(&store, ("2024-03-01", "510.5"), "2024-03-01T22:30:01Z");
    assert_spy_rows(
        &load_at(&store, CREATED),
        &[("2024-02-28", 500.0), ("2024-02-29", 501.0)],
    );
}

// R-1099 (3): a created_at with nanoseconds is not cut; the bound is created_at + 1 s.
#[test]
fn bound_of_a_created_at_with_a_fraction_is_not_cut() {
    let created = "2024-03-01T22:30:00.5Z";
    let inside = early_store();
    put(&inside, ("2024-03-01", "510.5"), "2024-03-01T22:30:01.4Z");
    assert_spy_rows(&load_at(&inside, created), &THREE_NEW);
    let outside = early_store();
    put(&outside, ("2024-03-01", "510.5"), "2024-03-01T22:30:01.5Z");
    assert_spy_rows(&load_at(&outside, created), &THREE_OLD);
}

// R-1099 (4): a version at the bound does not change the rebuilt text.
#[test]
fn rebuild_is_the_same_text_after_a_version_at_the_bound_is_stored() {
    let store = early_store();
    put(&store, ("2024-03-01", "510.5"), "2024-03-01T22:30:00.5Z");
    let before = build(&load_at(&store, CREATED), 1_000_000);
    assert!(before.contains("510.5"), "the bundle holds the close 510.5");
    put(&store, ("2024-03-01", "999"), "2024-03-01T22:30:01Z");
    let after = build(&load_at(&store, CREATED), 1_000_000);
    assert_eq!(before, after);
}

// R-1100 (1): created_at plus one second less one nanosecond.
#[test]
fn known_by_is_one_second_less_one_nanosecond_after_created_at() {
    assert_eq!(
        known_by(at(CREATED)).expect("a bound"),
        at("2024-03-01T22:30:00.999999999Z")
    );
}

// R-1100 (2): a created_at with nanoseconds.
#[test]
fn known_by_keeps_the_fraction_of_created_at() {
    assert_eq!(
        known_by(at("2024-03-01T22:30:00.5Z")).expect("a bound"),
        at("2024-03-01T22:30:01.499999999Z")
    );
}

// R-1100 (3): one second below the largest instant still has a bound.
#[test]
fn known_by_of_one_second_below_the_maximum_is_the_maximum_less_a_nanosecond() {
    let created = DateTime::<Utc>::MAX_UTC - TimeDelta::seconds(1);
    assert_eq!(
        known_by(created).expect("a bound"),
        DateTime::<Utc>::MAX_UTC - TimeDelta::nanoseconds(1)
    );
}

// R-1100 (4): the largest instant has no bound one second after it.
#[test]
fn known_by_of_the_maximum_is_invalid() {
    match known_by(DateTime::<Utc>::MAX_UTC) {
        Err(AgentError::Invalid(text)) => assert!(
            text.starts_with("no bound one second after "),
            "message was {text:?}"
        ),
        other => panic!("expected AgentError::Invalid, got {other:?}"),
    }
}
