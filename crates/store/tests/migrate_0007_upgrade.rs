//! R-710: a version-6 file store opens at version 7 with its rows kept and all
//! seven point-in-time tables present and empty; a second open changes nothing.
//! Cards: S1-X13, S1-R65.

use std::path::Path;

use pt_store::db::Store;

const TABLES: [&str; 7] = [
    "payloads",
    "fetches",
    "records",
    "documents",
    "features",
    "universe_snapshots",
    "text_models",
];

/// Builds a version-6 file from migrations 0001 to 0006 holding one bar.
fn write_v6(path: &Path) {
    let conn = rusqlite::Connection::open(path).unwrap();
    for sql in [
        include_str!("../migrations/0001_market.sql"),
        include_str!("../migrations/0002_trading.sql"),
        include_str!("../migrations/0003_ops.sql"),
        include_str!("../migrations/0004_append_only.sql"),
        include_str!("../migrations/0005_fixes.sql"),
        include_str!("../migrations/0006_order_events.sql"),
    ] {
        conn.execute_batch(sql).unwrap();
    }
    conn.pragma_update(None, "user_version", 6).unwrap();
    conn.execute(
        "INSERT INTO bars (symbol, date, adjustment, feed, fetched_at, open, high, low, close, \
         volume) VALUES ('SPY', '2024-03-01', 'raw', 'sip', '2024-03-01T21:00:00Z', '99.5', \
         '101.25', '98.75', '100', 1000)",
        [],
    )
    .unwrap();
}

type BarRow = (
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    String,
    i64,
);

fn bars(path: &Path) -> Vec<BarRow> {
    let conn = rusqlite::Connection::open(path).unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT symbol, date, adjustment, feed, fetched_at, open, high, low, close, volume \
             FROM bars",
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
                r.get(6)?,
                r.get(7)?,
                r.get(8)?,
                r.get(9)?,
            ))
        })
        .unwrap();
    rows.map(|r| r.unwrap()).collect()
}

fn expected_bars() -> Vec<BarRow> {
    vec![(
        "SPY".into(),
        "2024-03-01".into(),
        "raw".into(),
        "sip".into(),
        "2024-03-01T21:00:00Z".into(),
        "99.5".into(),
        "101.25".into(),
        "98.75".into(),
        "100".into(),
        1000,
    )]
}

fn user_version(path: &Path) -> i64 {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.query_row("PRAGMA user_version", [], |r| r.get(0))
        .unwrap()
}

fn count(path: &Path, table: &str) -> i64 {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.query_row(&format!("SELECT COUNT(*) FROM {table}"), [], |r| r.get(0))
        .unwrap()
}

// R-710: a version-6 file store holding one bar.
#[test]
fn version_6_file_store_opens_at_version_7_and_keeps_its_bar() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v6(&path);

    let store = Store::open(&path).expect("open version-6 database");
    assert!(store.schema_version().unwrap() >= 7);
    drop(store);
    assert_eq!(bars(&path), expected_bars());
    for table in TABLES {
        assert_eq!(count(&path, table), 0, "{table}");
    }
}

// R-710 edge: opening a second time changes nothing.
#[test]
fn reopening_the_migrated_store_changes_nothing() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v6(&path);
    let first = Store::open(&path).unwrap().schema_version().unwrap();
    assert!(first >= 7);
    let second = Store::open(&path).unwrap().schema_version().unwrap();
    assert_eq!(second, first);
    assert_eq!(user_version(&path), first);
    assert_eq!(bars(&path), expected_bars());
    for table in TABLES {
        assert_eq!(count(&path, table), 0, "{table}");
    }
}

// R-710 edge: a failing migration 0007 leaves version 6 and the bar (landed
// transaction rule of `db.rs`). A version-6 file that already has a trigger
// named `text_models_no_delete`, the last statement of 0007, makes 0007 fail
// after every table and the other triggers were created.
#[test]
fn failing_migration_0007_leaves_version_6_and_the_bar() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v6(&path);
    let conn = rusqlite::Connection::open(&path).unwrap();
    conn.execute_batch(
        "CREATE TRIGGER text_models_no_delete AFTER INSERT ON bars BEGIN SELECT 1; END;",
    )
    .unwrap();
    drop(conn);

    assert!(Store::open(&path).is_err());
    assert_eq!(user_version(&path), 6);
    assert_eq!(bars(&path), expected_bars());
    let conn = rusqlite::Connection::open(&path).unwrap();
    for table in TABLES {
        let found: i64 = conn
            .query_row(
                "SELECT COUNT(*) FROM sqlite_master WHERE name = ?1",
                [table],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(found, 0, "{table}");
    }
    let triggers: i64 = conn
        .query_row(
            "SELECT COUNT(*) FROM sqlite_master WHERE type = 'trigger' AND name = 'payloads_no_update'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(triggers, 0);
}
