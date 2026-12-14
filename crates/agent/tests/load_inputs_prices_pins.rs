//! R-975: the edges of `load_inputs` for `prices` and `previous_allocation` (D-289, D-285,
//! D-169, S65-X01; Arch 6.9 "`load_inputs`, exact").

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
const A: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;
/// R-975 states the close tolerance: 1e-9.
const TOL: f64 = 1e-9;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn bar_row(symbol: &str, date: &str, close: &str) -> BarRow {
    let price = Price::new(close.parse::<Decimal>().expect("a decimal")).expect("a price");
    BarRow {
        bar: Bar {
            symbol: Symbol::new(symbol).expect("a symbol"),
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

fn put_bars(store: &Store, rows: &[BarRow], fetched: &str) {
    store.upsert_bars(rows, at(fetched)).expect("bars stored");
}

fn put_proposal(
    store: &Store,
    session: &str,
    status: &str,
    reason: Option<&str>,
    json: Option<&str>,
) {
    let stored = store
        .put_proposal(&NewProposal {
            agent_id: AGENT_ID,
            session: day(session),
            seed: 7,
            bundle_sha256: "b",
            status,
            reason,
            allocation_json: json,
            allocatable_json: "[]",
            created_at: at(&format!("{session}T22:30:00Z")),
        })
        .expect("proposal stored");
    assert!(stored, "the row of {session} is new");
}

fn call(
    store: &Store,
    config: &Config,
    session: &str,
    created: &str,
) -> Result<BundleInputs, AgentError> {
    let allocatable: BTreeSet<String> = BTreeSet::new();
    load_inputs(
        store,
        config,
        AGENT_ID,
        &allocatable,
        day(session),
        at(created),
    )
}

fn load(store: &Store) -> BundleInputs {
    let config = parse(CONFIG).expect("the config parses");
    call(store, &config, "2024-03-01", "2024-03-01T22:30:00Z").expect("load_inputs succeeds")
}

fn load_seeds(store: &Store, seeds: Vec<u64>) -> Result<BundleInputs, AgentError> {
    let mut config = parse(CONFIG).expect("the config parses");
    config.model.seeds = seeds;
    call(store, &config, "2024-03-01", "2024-03-01T22:30:00Z")
}

fn listed(rows: &[PriceRow], symbol: &str) -> Vec<(NaiveDate, f64)> {
    let mut found: Vec<_> = rows
        .iter()
        .filter(|r| r.symbol == symbol)
        .map(|r| (r.date, r.close))
        .collect();
    found.sort_by_key(|(date, _)| *date);
    found
}

fn dates(rows: &[(NaiveDate, f64)]) -> Vec<NaiveDate> {
    rows.iter().map(|(date, _)| *date).collect()
}

#[test]
fn prices_count_bars_whatever_their_dates() {
    // R-975 (1): four bars, price_sessions 3: the last three, the 2023 bar dropped.
    let store = Store::open_in_memory().expect("a store");
    let rows =
        ["2023-06-01", "2024-02-20", "2024-02-28", "2024-03-01"].map(|d| bar_row("SPY", d, "500"));
    put_bars(&store, &rows, "2024-03-01T22:00:00Z");
    let spy = listed(&load(&store).prices, "SPY");
    assert_eq!(
        dates(&spy),
        [day("2024-02-20"), day("2024-02-28"), day("2024-03-01")]
    );
}

#[test]
fn prices_read_a_version_fetched_at_created_at_and_skip_a_later_only_bar() {
    // R-975 (2): the 02-29 bar fetched at 23:00 is not counted; the 03-01 bar fetched at
    // 22:30:00Z is read.
    let store = Store::open_in_memory().expect("a store");
    let early = [
        bar_row("SPY", "2024-02-27", "505"),
        bar_row("SPY", "2024-02-28", "506"),
    ];
    put_bars(&store, &early, "2024-03-01T22:00:00Z");
    let late = [bar_row("SPY", "2024-02-29", "507")];
    put_bars(&store, &late, "2024-03-01T23:00:00Z");
    let on_time = [bar_row("SPY", "2024-03-01", "510.5")];
    put_bars(&store, &on_time, "2024-03-01T22:30:00Z");
    let spy = listed(&load(&store).prices, "SPY");
    assert_eq!(
        dates(&spy),
        [day("2024-02-27"), day("2024-02-28"), day("2024-03-01")]
    );
    assert!((spy[2].1 - 510.5).abs() <= TOL, "close {}", spy[2].1);
}

#[test]
fn prices_hold_one_row_for_a_symbol_with_fewer_bars_than_sessions() {
    // R-975 (3): TLT has one bar of 1990, SPY none: one row.
    let store = Store::open_in_memory().expect("a store");
    put_bars(
        &store,
        &[bar_row("TLT", "1990-01-02", "80")],
        "2024-03-01T22:00:00Z",
    );
    let prices = load(&store).prices;
    assert_eq!(prices.len(), 1);
    assert_eq!(prices[0].symbol, "TLT");
    assert_eq!(prices[0].date, day("1990-01-02"));
    assert!((prices[0].close - 80.0).abs() <= TOL);
}

#[test]
fn empty_seeds_give_no_previous_allocation() {
    // R-975 (4): model.seeds empty, a valid row of seed 7 exists: Ok(None).
    let store = Store::open_in_memory().expect("a store");
    put_proposal(&store, "2024-02-29", "valid", None, Some(A));
    let inputs = load_seeds(&store, Vec::new()).expect("load_inputs succeeds");
    assert_eq!(inputs.previous_allocation, None);
}

#[test]
fn a_seed_above_i64_max_is_invalid() {
    // R-975 (5): 9223372036854775808 does not fit an i64.
    let store = Store::open_in_memory().expect("a store");
    let error = load_seeds(&store, vec![9_223_372_036_854_775_808]).expect_err("a refused seed");
    assert!(matches!(error, AgentError::Invalid(_)), "{error:?}");
}

#[test]
fn a_valid_row_without_an_allocation_gives_none_not_the_earlier_row() {
    // R-975 (6): the 02-29 row has no allocation; the 02-28 row is not used instead.
    let store = Store::open_in_memory().expect("a store");
    put_proposal(&store, "2024-02-28", "valid", None, Some(A));
    put_proposal(&store, "2024-02-29", "valid", None, None);
    assert_eq!(load(&store).previous_allocation, None);
}

#[test]
fn an_error_row_is_skipped_for_the_earlier_valid_row() {
    // R-975 (7): the 02-29 row has status error, reason tool_limit; the valid 02-28 row is read.
    let store = Store::open_in_memory().expect("a store");
    put_proposal(&store, "2024-02-28", "valid", None, Some(A));
    put_proposal(&store, "2024-02-29", "error", Some("tool_limit"), None);
    assert_eq!(
        load(&store).previous_allocation,
        Some(from_json(A).expect("an allocation"))
    );
}

#[test]
fn the_previous_session_is_any_earlier_date_without_a_calendar() {
    // R-975 (8): no calendar stored; the row of 03-01 is previous to 03-04, not to 03-01.
    let store = Store::open_in_memory().expect("a store");
    put_proposal(&store, "2024-03-01", "valid", None, Some(A));
    let config = parse(CONFIG).expect("the config parses");
    let next = call(&store, &config, "2024-03-04", "2024-03-04T22:30:00Z").expect("loads");
    assert_eq!(
        next.previous_allocation,
        Some(from_json(A).expect("an allocation"))
    );
    assert_eq!(load(&store).previous_allocation, None);
}
