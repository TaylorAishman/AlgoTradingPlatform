//! Tests for `gross_exposure` in `status.json` (R-606, D-39, G-50).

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

fn fill(store: &Store, sym: &str, qty: i64, price: &str) {
    store
        .append_ledger(&LedgerEntry {
            book: Book::Paper,
            date: day(),
            kind: "fill".into(),
            symbol: Some(Symbol::new(sym).unwrap()),
            qty,
            price: Some(dec(price)),
            cash_delta: -(Decimal::from(qty) * dec(price)),
            ref_id: Some(format!("f-{sym}")),
        })
        .unwrap();
}

fn bar(store: &Store, sym: &str, close: &str, feed: &str) {
    let c = Price::new(dec(close)).unwrap();
    store
        .upsert_bars(
            &[BarRow {
                bar: Bar {
                    symbol: Symbol::new(sym).unwrap(),
                    date: day(),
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

fn snapshot(store: &Store, positions_value: &str, equity: &str) {
    store
        .put_equity_snapshot(&EquitySnapshot {
            book: Book::Paper,
            date: day(),
            cash: dec("1000"),
            positions_value: dec(positions_value),
            equity: dec(equity),
            recorded_at: now(),
        })
        .unwrap();
}

fn gross(store: &Store, cfg: &pt_config::config::Config) -> Value {
    let inp = ReportInputs {
        store,
        cfg,
        stage: "paper",
        fidelity: &[],
        validation_signoff: None,
        now: now(),
    };
    let (_md, json) = write_status(&inp).unwrap();
    let v: Value = serde_json::from_str(&std::fs::read_to_string(json).unwrap()).unwrap();
    v["gross_exposure"].clone()
}

// R-606: +10 SPY at 143 and -5 TLT at 90, positions value 980, equity 100980:
// gross is 1880 / 100980 within 1e-9.
#[test]
fn gross_exposure_sums_absolute_position_values() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 10, "141");
    fill(&store, "TLT", -5, "92");
    bar(&store, "SPY", "143", &cfg.data.feed);
    bar(&store, "TLT", "90", &cfg.data.feed);
    snapshot(&store, "980", "100980");
    let g = gross(&store, &cfg).as_f64().expect("a number");
    assert!((g - 1880.0 / 100980.0).abs() < 1e-9, "got {g}");
}

// R-606: the long-only store of old 357 gives 1430 / 100020.
#[test]
fn gross_exposure_long_only_is_unchanged() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 10, "141");
    bar(&store, "SPY", "143", &cfg.data.feed);
    snapshot(&store, "1430", "100020");
    let g = gross(&store, &cfg).as_f64().expect("a number");
    assert!((g - 1430.0 / 100020.0).abs() < 1e-9, "got {g}");
}

// R-606 edge: a held symbol with no stored raw bar gives null.
#[test]
fn gross_exposure_is_null_when_a_held_symbol_has_no_bar() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 10, "141");
    fill(&store, "TLT", -5, "92");
    bar(&store, "SPY", "143", &cfg.data.feed);
    snapshot(&store, "980", "100980");
    assert!(gross(&store, &cfg).is_null());
}

// R-606 edge: equity 0 gives null.
#[test]
fn gross_exposure_is_null_when_equity_is_zero() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 10, "141");
    bar(&store, "SPY", "143", &cfg.data.feed);
    snapshot(&store, "1430", "0");
    assert!(gross(&store, &cfg).is_null());
}

// R-606 edge: no snapshot gives null.
#[test]
fn gross_exposure_is_null_without_a_snapshot() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    assert!(gross(&store, &cfg).is_null());
}
