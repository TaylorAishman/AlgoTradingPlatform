//! Pins for positions without a bar and for a gross sum above `Decimal::MAX` (R-645, R-646, D-85).

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_ops::report::{write_status, ReportInputs};
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::trading::{Book, EquitySnapshot, LedgerEntry};
use rust_decimal::Decimal;
use serde_json::Value;
use std::str::FromStr;

const BIG: &str = "50000000000000000000000000000";

fn dec(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

fn day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2026, 3, 2).unwrap()
}

fn now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 3, 2, 22, 0, 0).unwrap()
}

fn config(dir: &std::path::Path) -> pt_config::config::Config {
    pt_config::config::parse(&format!(
        "[run]\noutput_dir = {:?}\n\n[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n",
        dir.to_str().unwrap()
    ))
    .unwrap()
}

// The cash delta is zero: the product would be large for the big closes.
fn fill(store: &Store, sym: &str, qty: i64) {
    store
        .append_ledger(&LedgerEntry {
            book: Book::Paper,
            date: day(),
            kind: "fill".into(),
            symbol: Some(Symbol::new(sym).unwrap()),
            qty,
            price: Some(dec("1")),
            cash_delta: Decimal::ZERO,
            ref_id: Some(format!("f-{sym}")),
        })
        .unwrap();
}

fn bar(store: &Store, sym: &str, close: &str, feed: &str, date: NaiveDate) {
    let c = Price::new(dec(close)).unwrap();
    store
        .upsert_bars(
            &[BarRow {
                bar: Bar {
                    symbol: Symbol::new(sym).unwrap(),
                    date,
                    open: c,
                    high: c,
                    low: c,
                    close: c,
                    volume: 1000,
                },
                adjustment: Adjustment::Raw,
                feed: feed.into(),
            }],
            now(),
        )
        .unwrap();
}

fn snapshot(store: &Store, equity: &str) {
    store
        .put_equity_snapshot(&EquitySnapshot {
            book: Book::Paper,
            date: day(),
            cash: dec("1000"),
            positions_value: dec("0"),
            equity: dec(equity),
            recorded_at: now(),
        })
        .unwrap();
}

fn status(store: &Store, cfg: &pt_config::config::Config) -> (String, Value) {
    let inp = ReportInputs {
        store,
        cfg,
        stage: "paper",
        fidelity: &[],
        validation_signoff: None,
        now: now(),
    };
    let (md, json) = write_status(&inp).expect("write_status returns Ok");
    let v: Value = serde_json::from_str(&std::fs::read_to_string(json).unwrap()).unwrap();
    (std::fs::read_to_string(md).unwrap(), v)
}

fn entry<'a>(v: &'a Value, sym: &str) -> &'a Value {
    v["positions"]
        .as_array()
        .unwrap()
        .iter()
        .find(|p| p["symbol"] == sym)
        .unwrap_or_else(|| panic!("no entry for {sym}"))
}

fn keys(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    k.sort();
    k
}

// R-645: +10 SPY at 143, -5 TLT with no bar: two entries, TLT has three keys and a null value.
#[test]
fn held_symbol_without_a_bar_stays_with_a_null_value() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 10);
    fill(&store, "TLT", -5);
    bar(&store, "SPY", "143", &cfg.data.feed, day());
    snapshot(&store, "100980");
    let (md, v) = status(&store, &cfg);
    assert_eq!(v["positions"].as_array().unwrap().len(), 2);
    let tlt = entry(&v, "TLT");
    assert_eq!(keys(tlt), ["qty", "symbol", "value"]);
    assert_eq!(tlt["qty"], -5);
    assert!(tlt["value"].is_null(), "got {}", tlt["value"]);
    assert_eq!(entry(&v, "SPY")["value"], "1430");
    assert!(v["gross_exposure"].is_null());
    assert!(
        md.lines().any(|l| l == "| TLT | -5 | - |"),
        "status.md was:\n{md}"
    );
}

// R-645 edge: no held symbol has a bar, every entry has a null value.
#[test]
fn every_entry_is_null_when_no_held_symbol_has_a_bar() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 10);
    fill(&store, "TLT", -5);
    snapshot(&store, "100980");
    let (_md, v) = status(&store, &cfg);
    assert_eq!(v["positions"].as_array().unwrap().len(), 2);
    assert!(entry(&v, "SPY")["value"].is_null());
    assert!(entry(&v, "TLT")["value"].is_null());
    assert!(v["gross_exposure"].is_null());
}

// R-645 edge: a raw bar dated after the snapshot date counts as missing.
#[test]
fn bar_dated_after_the_snapshot_counts_as_missing() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 10);
    bar(
        &store,
        "SPY",
        "143",
        &cfg.data.feed,
        day().succ_opt().unwrap(),
    );
    snapshot(&store, "100980");
    let (_md, v) = status(&store, &cfg);
    assert!(entry(&v, "SPY")["value"].is_null());
    assert!(v["gross_exposure"].is_null());
}

// R-645 edge: a raw bar stored under a feed other than `data.feed` counts as missing.
#[test]
fn bar_under_another_feed_counts_as_missing() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    assert_eq!(cfg.data.feed, "sip");
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 10);
    bar(&store, "SPY", "143", "iex", day());
    snapshot(&store, "100980");
    let (_md, v) = status(&store, &cfg);
    assert!(entry(&v, "SPY")["value"].is_null());
    assert!(v["gross_exposure"].is_null());
}

// R-646: +1 SPY and -1 TLT at 5e28: both values are written, the sum is above Decimal::MAX.
#[test]
fn gross_is_null_when_the_sum_exceeds_decimal_max() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 1);
    fill(&store, "TLT", -1);
    bar(&store, "SPY", BIG, &cfg.data.feed, day());
    bar(&store, "TLT", BIG, &cfg.data.feed, day());
    snapshot(&store, "100000");
    let (_md, v) = status(&store, &cfg);
    assert_eq!(entry(&v, "SPY")["value"], BIG);
    assert_eq!(entry(&v, "TLT")["value"], format!("-{BIG}"));
    assert!(v["gross_exposure"].is_null());
}

// R-646 edge: the SPY position alone gives a number above 4e23.
#[test]
fn single_large_position_gives_a_numeric_gross() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 1);
    bar(&store, "SPY", BIG, &cfg.data.feed, day());
    snapshot(&store, "100000");
    let (_md, v) = status(&store, &cfg);
    let g = v["gross_exposure"].as_f64().expect("a number");
    assert!(g > 4e23, "got {g}");
}
