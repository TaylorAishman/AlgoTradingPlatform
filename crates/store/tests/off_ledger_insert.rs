//! R-595, R-596: `insert_order_off_ledger` stores the order, its creation event
//! and the off-ledger flag in one transaction, and changes nothing on a duplicate.

use std::path::Path;
use std::str::FromStr;

use chrono::NaiveDate;
use pt_core::order_state::OrderState;
use pt_core::types::{Side, Symbol};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::trading::OrderRow;
use rusqlite::Connection;
use rust_decimal::Decimal;

fn intent(id: &str) -> OrderRow {
    OrderRow {
        client_order_id: id.to_string(),
        decision_id: None,
        symbol: Symbol::new("SPY").unwrap(),
        side: Side::Sell,
        qty: 10,
        leg: 0,
        state: OrderState::Intent,
        broker_order_id: None,
        filled_qty: 0,
        reference_price: Decimal::from_str("500.25").unwrap(),
        trade_date: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
    }
}

/// Number of `order_events` rows for `id`, and how many have a NULL `from_state`.
fn events(path: &Path, id: &str) -> (i64, i64) {
    let conn = Connection::open(path).unwrap();
    conn.query_row(
        "SELECT COUNT(*), COUNT(*) FILTER (WHERE from_state IS NULL) \
         FROM order_events WHERE client_order_id = ?1",
        [id],
        |r| Ok((r.get(0)?, r.get(1)?)),
    )
    .unwrap()
}

// R-596
#[test]
fn stores_order_flag_and_one_creation_event_with_null_from_state() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    let row = intent("pt-flatten-1");
    store.insert_order_off_ledger(&row).unwrap();
    assert_eq!(store.order("pt-flatten-1").unwrap(), Some(row));
    assert!(store.is_off_ledger("pt-flatten-1").unwrap());
    assert_eq!(events(&path, "pt-flatten-1"), (1, 1));
}

// R-596
#[test]
fn works_on_an_in_memory_store() {
    let store = Store::open_in_memory().unwrap();
    let row = intent("pt-flatten-2");
    store.insert_order_off_ledger(&row).unwrap();
    assert_eq!(store.order("pt-flatten-2").unwrap(), Some(row));
    assert!(store.is_off_ledger("pt-flatten-2").unwrap());
}

// R-596
#[test]
fn a_failing_event_insert_leaves_no_order_and_no_flag() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    store
        .execute_raw(
            "CREATE TRIGGER no_events BEFORE INSERT ON order_events \
             BEGIN SELECT RAISE(ABORT, 'no events'); END",
        )
        .unwrap();
    let row = intent("pt-flatten-3");
    assert!(store.insert_order_off_ledger(&row).is_err());
    assert_eq!(store.order("pt-flatten-3").unwrap(), None);
    assert_eq!(events(&path, "pt-flatten-3"), (0, 0));
}

// R-595
#[test]
fn a_stored_id_is_duplicate_and_stays_on_ledger_with_one_event() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    let row = intent("pt-flatten-4");
    store.insert_order(&row).unwrap();
    let err = store.insert_order_off_ledger(&row).unwrap_err();
    assert!(matches!(err, StoreError::Duplicate(_)), "got {err:?}");
    assert!(!store.is_off_ledger("pt-flatten-4").unwrap());
    assert_eq!(events(&path, "pt-flatten-4"), (1, 1));
    assert_eq!(store.order("pt-flatten-4").unwrap(), Some(row));
}

/// The `at` of every `order_events` row for `id`, in insertion order.
fn event_times(path: &Path, id: &str) -> Vec<String> {
    let conn = Connection::open(path).unwrap();
    let mut stmt = conn
        .prepare("SELECT at FROM order_events WHERE client_order_id = ?1 ORDER BY id")
        .unwrap();
    let rows = stmt.query_map([id], |r| r.get(0)).unwrap();
    rows.map(|r| r.unwrap()).collect()
}

// R-596 edge: quantity 0 is stored (schema allows it, unchanged).
#[test]
fn quantity_zero_is_stored() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    let mut row = intent("pt-flatten-5");
    row.qty = 0;
    store.insert_order_off_ledger(&row).unwrap();
    assert_eq!(store.order("pt-flatten-5").unwrap(), Some(row));
    assert!(store.is_off_ledger("pt-flatten-5").unwrap());
    assert_eq!(events(&path, "pt-flatten-5"), (1, 1));
}

// R-596 edge: quantity above i64::MAX is `Codec` (unchanged) and stores nothing.
#[test]
fn quantity_above_i64_max_is_codec_and_stores_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    let mut row = intent("pt-flatten-6");
    row.qty = u64::try_from(i64::MAX).unwrap() + 1;
    let err = store.insert_order_off_ledger(&row).unwrap_err();
    assert!(matches!(err, StoreError::Codec(_)), "got {err:?}");
    assert_eq!(store.order("pt-flatten-6").unwrap(), None);
    assert!(matches!(
        store.is_off_ledger("pt-flatten-6"),
        Err(StoreError::NotFound(_))
    ));
    assert_eq!(events(&path, "pt-flatten-6"), (0, 0));
}

// R-596 edge: the creation event is at 00:00 UTC of the trade date (pin G-01).
#[test]
fn creation_event_is_at_midnight_utc_of_the_trade_date() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    store
        .insert_order_off_ledger(&intent("pt-flatten-7"))
        .unwrap();
    assert_eq!(
        event_times(&path, "pt-flatten-7"),
        vec!["2026-12-01T00:00:00Z".to_string()]
    );
}
