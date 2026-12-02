//! Tests for position values that overflow in `status.json` (R-606, D-78).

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

const MAX: &str = "79228162514264337593543950335";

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

// The cash delta is zero: the product would itself overflow at `Decimal::MAX`.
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

fn snapshot(store: &Store) {
    store
        .put_equity_snapshot(&EquitySnapshot {
            book: Book::Paper,
            date: day(),
            cash: dec("1000"),
            positions_value: dec("0"),
            equity: dec("100000"),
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

// R-606: +2 SPY at Decimal::MAX with +10 TLT at 90 gives Ok, SPY value null,
// TLT value "900", gross_exposure null and the status.md line.
#[test]
fn overflowing_position_has_null_value_and_the_other_keeps_its_value() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 2);
    fill(&store, "TLT", 10);
    bar(&store, "SPY", MAX, &cfg.data.feed);
    bar(&store, "TLT", "90", &cfg.data.feed);
    snapshot(&store);
    let (md, v) = status(&store, &cfg);
    let spy = entry(&v, "SPY");
    assert_eq!(spy["qty"], 2);
    assert!(spy["value"].is_null(), "got {}", spy["value"]);
    assert_eq!(entry(&v, "TLT")["value"], "900");
    assert!(v["gross_exposure"].is_null());
    assert!(
        md.lines().any(|l| l == "| SPY | 2 | - |"),
        "status.md was:\n{md}"
    );
}

// R-606 edge (cell B): +1 SPY at Decimal::MAX keeps its value and gross is a large number.
#[test]
fn one_share_at_decimal_max_keeps_its_value() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", 1);
    bar(&store, "SPY", MAX, &cfg.data.feed);
    snapshot(&store);
    let (_md, v) = status(&store, &cfg);
    assert_eq!(entry(&v, "SPY")["value"], MAX);
    let g = v["gross_exposure"].as_f64().expect("a number");
    assert!(g > 7e23, "got {g}");
}

// R-606 edge (cell P): -2 SPY at Decimal::MAX gives null value and null gross.
#[test]
fn short_two_shares_at_decimal_max_is_null() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = config(dir.path());
    let store = Store::open_in_memory().unwrap();
    fill(&store, "SPY", -2);
    bar(&store, "SPY", MAX, &cfg.data.feed);
    snapshot(&store);
    let (_md, v) = status(&store, &cfg);
    assert!(entry(&v, "SPY")["value"].is_null());
    assert!(v["gross_exposure"].is_null());
}
