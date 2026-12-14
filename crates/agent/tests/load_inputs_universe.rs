//! R-828: `universe` is the stored snapshot of the session, else the configured universe with
//! kind `stock` for a `[[stocks]]` symbol and `etf` otherwise. Revision 15 (D-287, Q-R30): `prices` follow every row of the bundle universe and
//! `fundamentals` follow each universe row of kind `stock`; a symbol that `Symbol::new` refuses
//! in the snapshot is an `AgentError::Invalid`.

use std::collections::BTreeSet;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{BundleInputs, UniverseRow};
use pt_agent::error::AgentError;
use pt_agent::store_view::load_inputs;
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::pit::{NewFeature, UniverseMember};

const AGENT: &str = "[agent]\ntools = [\"tsmom-v1\"]\nprice_sessions = 3\n";
const AAPL: &str = "[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n";
const NVDA: &str = "[[stocks]]\nsymbol = \"NVDA\"\ncik = \"1045810\"\nsic = 3674\n\n";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn config(symbols: &[&str], stocks: &str) -> Config {
    let universe: String = symbols
        .iter()
        .map(|s| {
            format!(
                "[[universe]]\nsymbol = \"{s}\"\nasset_class = \"equity\"\nshortable = true\n\n"
            )
        })
        .collect();
    parse(&format!("{universe}{stocks}{AGENT}")).expect("the config parses")
}

fn try_load(store: &Store, cfg: &Config) -> Result<BundleInputs, AgentError> {
    load_inputs(
        store,
        cfg,
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        day("2024-03-01"),
        at("2024-03-01T22:30:00Z"),
    )
}

fn load(store: &Store, cfg: &Config) -> BundleInputs {
    try_load(store, cfg).expect("load_inputs succeeds")
}

fn snapshot(store: &Store, date: &str, members: &[(&str, &str)]) {
    let rows: Vec<UniverseMember> = members
        .iter()
        .map(|(symbol, kind)| UniverseMember {
            symbol: symbol.to_string(),
            kind: kind.to_string(),
            tradable: true,
        })
        .collect();
    store
        .put_universe_snapshot(day(date), &rows)
        .expect("snapshot stored");
}

/// One adjusted `sip` bar of each symbol dated 2024-03-01, fetched 22:00:00Z.
fn bars(store: &Store, symbols: &[&str]) {
    let price = Price::new("100".parse().expect("a decimal")).expect("a price");
    let rows: Vec<BarRow> = symbols
        .iter()
        .map(|s| BarRow {
            bar: Bar {
                symbol: Symbol::new(s).expect("a symbol"),
                date: day("2024-03-01"),
                open: price,
                high: price,
                low: price,
                close: price,
                volume: 1,
            },
            adjustment: Adjustment::All,
            feed: "sip".to_string(),
        })
        .collect();
    store
        .upsert_bars(&rows, at("2024-03-01T22:00:00Z"))
        .expect("bars stored");
}

fn gpa(store: &Store, symbols: &[&str]) {
    let rows: Vec<NewFeature> = symbols
        .iter()
        .map(|s| NewFeature {
            entity: s,
            name: "gpa",
            version: 1,
            period: "2023-12-31",
            value: 0.25,
            available_at: at("2024-02-01T12:00:00Z"),
            computed_at: at("2024-03-01T20:00:00Z"),
            inputs_sha256: "g",
        })
        .collect();
    store.put_features(&rows).expect("features stored");
}

fn rows(members: &[(&str, &str)]) -> Vec<UniverseRow> {
    members
        .iter()
        .map(|(symbol, kind)| UniverseRow {
            symbol: symbol.to_string(),
            kind: kind.to_string(),
        })
        .collect()
}

fn priced(inputs: &BundleInputs) -> Vec<String> {
    let mut listed: Vec<String> = inputs.prices.iter().map(|r| r.symbol.clone()).collect();
    listed.sort();
    listed
}

fn funded(inputs: &BundleInputs) -> Vec<String> {
    let mut listed: Vec<String> = inputs
        .fundamentals
        .iter()
        .map(|r| r.symbol.clone())
        .collect();
    listed.sort();
    listed
}

#[test]
fn universe_is_the_snapshot_of_the_session() {
    // R-828: snapshot of 2024-03-01 SPY `etf`, AAPL `stock` gives AAPL then SPY, and not TLT.
    let cfg = config(&["SPY", "TLT"], "");
    let store = Store::open_in_memory().expect("a store");
    snapshot(&store, "2024-03-01", &[("SPY", "etf"), ("AAPL", "stock")]);
    let expected = rows(&[("AAPL", "stock"), ("SPY", "etf")]);
    assert_eq!(load(&store, &cfg).universe, expected);
}

#[test]
fn a_snapshot_of_another_date_gives_the_configured_universe() {
    // R-828: with a snapshot of 2024-02-29 only, `universe` is the configured SPY and TLT.
    let cfg = config(&["SPY", "TLT"], "");
    let store = Store::open_in_memory().expect("a store");
    snapshot(&store, "2024-02-29", &[("SPY", "etf"), ("AAPL", "stock")]);
    let expected = rows(&[("SPY", "etf"), ("TLT", "etf")]);
    assert_eq!(load(&store, &cfg).universe, expected);
}

#[test]
fn configured_kinds_follow_the_stocks_tables() {
    // R-828 (Revision 12): AAPL in `[[stocks]]` is `stock`; without `[[stocks]]` all are `etf`.
    let store = Store::open_in_memory().expect("a store");
    let with_stocks = config(&["SPY", "TLT", "AAPL"], AAPL);
    let expected = rows(&[("AAPL", "stock"), ("SPY", "etf"), ("TLT", "etf")]);
    assert_eq!(load(&store, &with_stocks).universe, expected);
    let without = config(&["SPY", "TLT", "AAPL"], "");
    let expected = rows(&[("AAPL", "etf"), ("SPY", "etf"), ("TLT", "etf")]);
    assert_eq!(load(&store, &without).universe, expected);
}

#[test]
fn prices_follow_the_snapshot_universe_and_else_the_configured_one() {
    // R-828 (a): snapshot AAPL, SPY gives one row of each and none of TLT; without it SPY, TLT.
    let cfg = config(&["SPY", "TLT"], "");
    let store = Store::open_in_memory().expect("a store");
    bars(&store, &["SPY", "TLT", "AAPL"]);
    assert_eq!(priced(&load(&store, &cfg)), ["SPY", "TLT"]);
    snapshot(&store, "2024-03-01", &[("AAPL", "stock"), ("SPY", "etf")]);
    assert_eq!(priced(&load(&store, &cfg)), ["AAPL", "SPY"]);
}

#[test]
fn fundamentals_follow_the_stock_rows_of_the_universe() {
    // R-828 (b): snapshot AAPL, MSFT stock and NVDA etf gives AAPL and MSFT, not NVDA; without
    // it the `[[stocks]]` AAPL and NVDA, not MSFT.
    let cfg = config(&["SPY", "AAPL", "NVDA"], &format!("{AAPL}{NVDA}"));
    let store = Store::open_in_memory().expect("a store");
    gpa(&store, &["AAPL", "MSFT", "NVDA"]);
    assert_eq!(funded(&load(&store, &cfg)), ["AAPL", "NVDA"]);
    let members = [
        ("AAPL", "stock"),
        ("MSFT", "stock"),
        ("NVDA", "etf"),
        ("SPY", "etf"),
    ];
    snapshot(&store, "2024-03-01", &members);
    assert_eq!(funded(&load(&store, &cfg)), ["AAPL", "MSFT"]);
}

#[test]
fn a_snapshot_symbol_that_symbol_new_refuses_is_invalid() {
    // R-828 (c): the row `spy` is refused by `Symbol::new`.
    let cfg = config(&["SPY"], "");
    let store = Store::open_in_memory().expect("a store");
    snapshot(&store, "2024-03-01", &[("spy", "etf"), ("AAPL", "stock")]);
    let error = try_load(&store, &cfg).expect_err("a refused symbol");
    assert!(matches!(error, AgentError::Invalid(_)), "{error:?}");
}
