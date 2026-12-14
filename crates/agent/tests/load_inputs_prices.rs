//! R-742: `load_inputs` fills `prices` as of `created_at` and `previous_allocation` (D-133,
//! S65-X01, D-257, D-263; Arch 6.9 "`BundleInputs`, filled", rows `prices`, `previous_allocation`).

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{BundleInputs, PriceRow};
use pt_agent::error::AgentError;
use pt_agent::proposal::from_json;
use pt_agent::store_view::load_inputs;
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_store::market::BarRow;
use rust_decimal::Decimal;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"treasury\"\nshortable = false\n\n\
[agent]\ntools = [\"tsmom-v1\"]\nprice_sessions = 3\n\n[model]\nseeds = [7, 8]\n";
const AGENT_ID: &str = "agent-0123456789abcdef";
const SIXTY: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;
const OTHER: &str = r#"{"allocation":{"tsmom-v1":"0.1"},"cash":"0.9"}"#;
/// R-742 states the close tolerance: 1e-9.
const TOL: f64 = 1e-9;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn px(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

fn bar_row(symbol: &str, date: NaiveDate, close: Decimal) -> BarRow {
    let price = Price::new(close).expect("a price");
    BarRow {
        bar: Bar {
            symbol: Symbol::new(symbol).expect("a symbol"),
            date,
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

fn proposal(session: NaiveDate, seed: i64, json: &str) -> NewProposal<'_> {
    NewProposal {
        agent_id: AGENT_ID,
        session,
        seed,
        bundle_sha256: "b",
        status: "valid",
        reason: None,
        allocation_json: Some(json),
        allocatable_json: "[]",
        created_at: at("2024-03-01T22:30:00Z"),
    }
}

fn config() -> Config {
    parse(CONFIG).expect("the config parses")
}

fn try_load(store: &Store) -> Result<BundleInputs, AgentError> {
    let allocatable: BTreeSet<String> = BTreeSet::new();
    load_inputs(
        store,
        &config(),
        AGENT_ID,
        &allocatable,
        day("2024-03-01"),
        at("2024-03-01T22:30:00Z"),
    )
}

fn load(store: &Store) -> BundleInputs {
    try_load(store).expect("load_inputs succeeds")
}

fn put(store: &Store, rows: &[BarRow], fetched: &str) {
    store.upsert_bars(rows, at(fetched)).expect("bars stored");
}

fn closes(rows: &[PriceRow]) -> Vec<(String, NaiveDate, f64)> {
    let mut listed: Vec<_> = rows
        .iter()
        .map(|r| (r.symbol.clone(), r.date, r.close))
        .collect();
    listed.sort_by(|a, b| (&a.0, a.1).cmp(&(&b.0, b.1)));
    listed
}

#[test]
fn prices_list_the_last_sessions_as_of_created_at() {
    // R-742: price_sessions 3 gives 02-28, 02-29, 03-01 of SPY; the 03-01 bar fetched 22:00:00Z
    // is used (510.5), its version fetched 23:00:00Z (999) is not; 03-04 is not listed; a raw
    // bar and a bar of another feed are not read; TLT has no bar and no row.
    let store = Store::open_in_memory().expect("a store");
    let spy = |date: &str, close: &str| bar_row("SPY", day(date), px(close));
    let first = [
        spy("2024-02-27", "501"),
        spy("2024-02-28", "505"),
        spy("2024-02-29", "507.25"),
        spy("2024-03-01", "510.5"),
        spy("2024-03-04", "520"),
    ];
    let other_series = [
        BarRow {
            adjustment: Adjustment::Raw,
            ..spy("2024-03-01", "1")
        },
        BarRow {
            feed: "iex".to_string(),
            ..spy("2024-02-29", "2")
        },
    ];
    put(&store, &first, "2024-03-01T22:00:00Z");
    put(&store, &other_series, "2024-03-01T22:00:00Z");
    put(&store, &[spy("2024-03-01", "999")], "2024-03-01T23:00:00Z");
    let listed = closes(&load(&store).prices);
    let keys: Vec<_> = listed.iter().map(|(s, d, _)| (s.as_str(), *d)).collect();
    assert_eq!(
        keys,
        [
            ("SPY", day("2024-02-28")),
            ("SPY", day("2024-02-29")),
            ("SPY", day("2024-03-01")),
        ]
    );
    let expected = [505.0, 507.25, 510.5];
    assert!(
        listed
            .iter()
            .zip(expected)
            .all(|((_, _, got), want)| (got - want).abs() <= TOL),
        "closes {listed:?}"
    );
}

#[test]
fn prices_keep_the_symbol_of_each_universe_row() {
    // R-742: each universe symbol lists its own closes.
    let store = Store::open_in_memory().expect("a store");
    let rows = [
        bar_row("TLT", day("2024-03-01"), px("95.5")),
        bar_row("SPY", day("2024-03-01"), px("510.5")),
    ];
    put(&store, &rows, "2024-03-01T22:00:00Z");
    let listed = closes(&load(&store).prices);
    let keys: Vec<_> = listed.iter().map(|(s, d, _)| (s.as_str(), *d)).collect();
    assert_eq!(
        keys,
        [("SPY", day("2024-03-01")), ("TLT", day("2024-03-01"))]
    );
    assert!((listed[0].2 - 510.5).abs() <= TOL && (listed[1].2 - 95.5).abs() <= TOL);
}

#[test]
fn previous_allocation_is_the_primary_seed_effective_one_before_the_session() {
    // R-742: seeds [7, 8], so 7 is primary; its valid proposal of 2024-02-29 is read; a
    // proposal of 2024-03-01 itself and one of seed 8 are not used.
    let store = Store::open_in_memory().expect("a store");
    for p in [
        proposal(day("2024-02-29"), 7, SIXTY),
        proposal(day("2024-03-01"), 7, OTHER),
        proposal(day("2024-02-29"), 8, OTHER),
    ] {
        assert!(store.put_proposal(&p).expect("stored"));
    }
    let inputs = load(&store);
    assert_eq!(
        inputs.previous_allocation,
        Some(from_json(SIXTY).expect("an allocation"))
    );
    assert!(inputs.prices.is_empty());
}

#[test]
fn previous_allocation_is_none_without_a_stored_row_before_the_session() {
    // R-742: no stored row gives None; neither does a proposal of the session itself.
    let store = Store::open_in_memory().expect("a store");
    assert_eq!(load(&store).previous_allocation, None);
    store
        .put_proposal(&proposal(day("2024-03-01"), 7, OTHER))
        .expect("stored");
    assert_eq!(load(&store).previous_allocation, None);
}

#[test]
fn a_stored_allocation_that_from_json_refuses_returns_a_proposal_error() {
    // Arch 6.9 "Readings of the architect": the error of `from_json` is returned as such.
    let store = Store::open_in_memory().expect("a store");
    store
        .put_proposal(&proposal(day("2024-02-29"), 7, r#"{"allocation":{}}"#))
        .expect("stored");
    let error = try_load(&store).expect_err("a refused allocation");
    assert!(matches!(error, AgentError::Proposal(_)), "{error:?}");
}
