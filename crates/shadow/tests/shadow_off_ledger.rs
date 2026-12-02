//! R-603: the shadow comparison leaves out off-ledger orders.

mod common;

use common::*;
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::order_state::OrderState;
use pt_core::types::{Adjustment, Bar, Side};
use pt_shadow::daily::shadow_day;
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::trading::{Book, EquitySnapshot, LedgerEntry, OrderRow};
use rust_decimal::Decimal;

/// Returns closer to zero than this are treated as zero.
const TOL: f64 = 1e-12;

fn spy_config() -> Config {
    parse(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
         [cost.shadow]\nspread_bps = 10\n",
    )
    .expect("valid config")
}

fn flatten_order() -> OrderRow {
    OrderRow {
        client_order_id: "pt-flatten-20240301-SPY".to_string(),
        decision_id: None,
        symbol: sym("SPY"),
        side: Side::Sell,
        qty: 10,
        leg: 1,
        state: OrderState::Filled,
        broker_order_id: Some("b-flat".to_string()),
        filled_qty: 10,
        reference_price: dec("141"),
        trade_date: d(2024, 3, 1),
    }
}

/// Opening 100000 on 2024-02-29, flat snapshots of 100000 on both dates, raw
/// SPY bars for both dates (open 141, close 143 on 2024-03-01).
fn store_with_order(off_ledger: bool) -> Store {
    let store = Store::open_in_memory().expect("store");
    store
        .put_sessions(&[d(2024, 2, 29), d(2024, 3, 1)])
        .unwrap();
    let bar = |date, open: i64, close: i64| BarRow {
        bar: Bar {
            symbol: sym("SPY"),
            date,
            open: Price::new(Decimal::from(open)).unwrap(),
            high: Price::new(Decimal::from(open.max(close))).unwrap(),
            low: Price::new(Decimal::from(open.min(close))).unwrap(),
            close: Price::new(Decimal::from(close)).unwrap(),
            volume: 1_000_000,
        },
        adjustment: Adjustment::Raw,
        feed: "sip".to_string(),
    };
    store
        .upsert_bars(
            &[bar(d(2024, 2, 29), 140, 141), bar(d(2024, 3, 1), 141, 143)],
            at(2024, 3, 2, 0, 0),
        )
        .unwrap();
    store
        .append_ledger(&LedgerEntry {
            book: Book::Paper,
            date: d(2024, 2, 29),
            kind: "opening".to_string(),
            symbol: None,
            qty: 0,
            price: None,
            cash_delta: dec("100000"),
            ref_id: None,
        })
        .unwrap();
    for date in [d(2024, 2, 29), d(2024, 3, 1)] {
        store
            .put_equity_snapshot(&EquitySnapshot {
                book: Book::Paper,
                date,
                cash: dec("100000"),
                positions_value: dec("0"),
                equity: dec("100000"),
                recorded_at: at(2024, 3, 1, 21, 0),
            })
            .unwrap();
    }
    if off_ledger {
        store.insert_order_off_ledger(&flatten_order()).unwrap();
    } else {
        store.insert_order(&flatten_order()).unwrap();
    }
    store
}

// R-603
#[test]
fn off_ledger_order_is_left_out_of_the_shadow_day() {
    let store = store_with_order(true);
    assert!(store.is_off_ledger("pt-flatten-20240301-SPY").unwrap());

    let day = shadow_day(&store, &spy_config(), d(2024, 3, 1)).unwrap();

    assert!(day.shadow_return.abs() <= TOL, "{}", day.shadow_return);
    assert!(day.diff.abs() <= TOL, "{}", day.diff);
}

// R-603
#[test]
fn the_same_order_on_ledger_moves_the_shadow_return() {
    let store = store_with_order(false);
    assert!(!store.is_off_ledger("pt-flatten-20240301-SPY").unwrap());

    let day = shadow_day(&store, &spy_config(), d(2024, 3, 1)).unwrap();

    assert!(day.shadow_return.abs() > TOL, "{}", day.shadow_return);
}
