//! R-598: migration 0006 makes `order_events` append-only and keeps every row.
//! Cards: S1-X13, S1-R65 (store what was received, never overwrite it).

use std::path::Path;
use std::str::FromStr;

use chrono::{TimeZone, Utc};
use pt_core::order_state::OrderState;
use pt_core::types::{Side, Symbol};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::trading::OrderRow;
use rust_decimal::Decimal;

type EventRow = (String, Option<String>, String, i64, Option<String>, String);

/// Builds an empty version-5 file from migration files 0001 to 0005.
fn write_v5_schema(path: &Path) -> rusqlite::Connection {
    let conn = rusqlite::Connection::open(path).unwrap();
    for sql in [
        include_str!("../migrations/0001_market.sql"),
        include_str!("../migrations/0002_trading.sql"),
        include_str!("../migrations/0003_ops.sql"),
        include_str!("../migrations/0004_append_only.sql"),
        include_str!("../migrations/0005_fixes.sql"),
    ] {
        conn.execute_batch(sql).unwrap();
    }
    conn.pragma_update(None, "user_version", 5).unwrap();
    conn
}

/// Builds a version-5 file from migration files 0001 to 0005 holding one
/// order with two events.
fn write_v5(path: &Path) {
    let conn = write_v5_schema(path);
    conn.execute(
        "INSERT INTO orders (client_order_id, decision_id, symbol, side, qty, leg, state, \
         broker_order_id, filled_qty, reference_price, trade_date) \
         VALUES ('c1', NULL, 'SPY', 'buy', 10, 0, 'submitted', 'b1', 0, '123.45', '2024-03-01')",
        [],
    )
    .unwrap();
    conn.execute_batch(
        "INSERT INTO order_events (client_order_id, from_state, to_state, filled_qty, \
         broker_order_id, at) VALUES ('c1', NULL, 'intent', 0, NULL, '2024-03-01T00:00:00Z'); \
         INSERT INTO order_events (client_order_id, from_state, to_state, filled_qty, \
         broker_order_id, at) VALUES ('c1', 'intent', 'submitted', 0, 'b1', '2024-03-01T14:30:00Z');",
    )
    .unwrap();
}

fn events(path: &Path) -> Vec<EventRow> {
    let conn = rusqlite::Connection::open(path).unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT client_order_id, from_state, to_state, filled_qty, broker_order_id, at \
             FROM order_events ORDER BY id",
        )
        .unwrap();
    let rows = stmt
        .query_map([], |r| {
            Ok((
                r.get(0)?,
                r.get(1)?,
                r.get(2)?,
                r.get(3)?,
                r.get(4)?,
                r.get(5)?,
            ))
        })
        .unwrap();
    rows.map(|r| r.unwrap()).collect()
}

fn expected_events() -> Vec<EventRow> {
    vec![
        (
            "c1".to_string(),
            None,
            "intent".to_string(),
            0,
            None,
            "2024-03-01T00:00:00Z".to_string(),
        ),
        (
            "c1".to_string(),
            Some("intent".to_string()),
            "submitted".to_string(),
            0,
            Some("b1".to_string()),
            "2024-03-01T14:30:00Z".to_string(),
        ),
    ]
}

fn order(id: &str) -> OrderRow {
    OrderRow {
        client_order_id: id.to_string(),
        decision_id: None,
        symbol: Symbol::new("SPY").unwrap(),
        side: Side::Buy,
        qty: 10,
        leg: 0,
        state: OrderState::Intent,
        broker_order_id: None,
        filled_qty: 0,
        reference_price: Decimal::from_str("123.45").unwrap(),
        trade_date: chrono::NaiveDate::from_ymd_opt(2024, 3, 1).unwrap(),
    }
}

// R-598
#[test]
fn version_5_database_opens_at_version_6_and_keeps_order_and_events() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v5(&path);

    let store = Store::open(&path).expect("open version-5 database");
    assert_eq!(store.schema_version().unwrap(), 8);
    let mut expected = order("c1");
    expected.state = OrderState::Submitted;
    expected.broker_order_id = Some("b1".to_string());
    assert_eq!(store.order("c1").unwrap(), Some(expected));
    drop(store);
    assert_eq!(events(&path), expected_events());
}

// R-598
#[test]
fn order_events_reject_update_and_delete_after_migration() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v5(&path);
    let store = Store::open(&path).unwrap();

    assert!(store
        .execute_raw("UPDATE order_events SET to_state = 'x'")
        .is_err());
    assert!(store.execute_raw("DELETE FROM order_events").is_err());
    drop(store);
    assert_eq!(events(&path), expected_events());
}

// R-598
#[test]
fn insert_order_and_set_order_state_each_add_one_event_after_migration() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v5(&path);
    let store = Store::open(&path).unwrap();

    store.insert_order(&order("c2")).unwrap();
    assert_event_count(&path, 3);
    let at = Utc.with_ymd_and_hms(2024, 3, 1, 15, 0, 0).unwrap();
    store
        .set_order_state("c2", OrderState::Submitted, 0, Some("b2"), at)
        .unwrap();
    assert_event_count(&path, 4);
}

fn assert_event_count(path: &Path, n: usize) {
    assert_eq!(events(path).len(), n);
}

// R-598
#[test]
fn new_in_memory_database_is_at_version_6_and_rejects_event_changes() {
    let store = Store::open_in_memory().unwrap();
    assert_eq!(store.schema_version().unwrap(), 8);
    store.insert_order(&order("c1")).unwrap();
    assert!(store
        .execute_raw("UPDATE order_events SET to_state = 'x'")
        .is_err());
    assert!(store.execute_raw("DELETE FROM order_events").is_err());
}

// R-598 edge: opening twice changes nothing.
#[test]
fn reopening_a_migrated_database_stays_at_version_6_with_same_events() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v5(&path);
    drop(Store::open(&path).unwrap());
    let store = Store::open(&path).unwrap();
    assert_eq!(store.schema_version().unwrap(), 8);
    drop(store);
    assert_eq!(events(&path), expected_events());
}

fn user_version(path: &Path) -> i64 {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap()
}

// R-598 edge: an empty version-5 database opens at 6.
#[test]
fn empty_version_5_database_opens_at_version_6() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    drop(write_v5_schema(&path));
    let store = Store::open(&path).expect("open empty version-5 database");
    assert_eq!(store.schema_version().unwrap(), 8);
    store.insert_order(&order("c1")).unwrap();
    assert!(store.execute_raw("DELETE FROM order_events").is_err());
    drop(store);
    assert_eq!(events(&path).len(), 1);
}

// R-598 edge: version 9 is `SchemaTooNew` (unchanged) and stays at 9.
#[test]
fn version_9_database_is_schema_too_new() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v5(&path);
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.pragma_update(None, "user_version", 9).unwrap();
    drop(conn);
    match Store::open(&path) {
        Err(StoreError::SchemaTooNew { found, supported }) => {
            assert_eq!(found, 9);
            assert_eq!(supported, 8);
        }
        other => panic!("expected SchemaTooNew, got {other:?}"),
    }
    assert_eq!(user_version(&path), 9);
    assert_eq!(events(&path), expected_events());
}

// R-598 edge: a failing migration 0006 leaves version 5 (unchanged rule of
// `db.rs`). A version-5 file that already has a trigger named
// `order_events_no_update` makes 0006's CREATE TRIGGER fail.
#[test]
fn failing_migration_0006_leaves_version_5_and_the_events() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v5(&path);
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch(
        "CREATE TRIGGER order_events_no_update AFTER INSERT ON order_events \
         BEGIN SELECT 1; END;",
    )
    .unwrap();
    drop(conn);

    assert!(Store::open(&path).is_err());
    assert_eq!(user_version(&path), 5);
    assert_eq!(events(&path), expected_events());
    let conn = rusqlite::Connection::open(&path).unwrap();
    let delete_triggers: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master \
             WHERE type = 'trigger' AND name = 'order_events_no_delete'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(delete_triggers, 0);
    conn.execute("DELETE FROM order_events", []).unwrap();
}
