//! R-710: migration 0007 creates the seven point-in-time tables, STRICT, and
//! keeps every stored row.
//! R-711: each of them refuses UPDATE and DELETE with `<table> is append-only`.
//! Cards: S1-X13, S1-R65 (store what was received, never overwrite it), D-135.

use std::path::Path;

use pt_store::db::Store;

// D61 covers three tables; D62 extends this list to the seven of R-710.
const TABLES: [&str; 3] = ["payloads", "fetches", "records"];

/// One valid INSERT per table and a no-op-looking UPDATE of one column.
fn insert_sql(table: &str) -> &'static str {
    match table {
        "payloads" => {
            "INSERT INTO payloads (sha256, source, request_key, received_at, body) \
             VALUES ('h1', 's', 'k', '2024-03-01T15:00:05Z', x'ff0041')"
        }
        "fetches" => {
            "INSERT INTO fetches (source, request_key, started_at, status, sha256, error) \
             VALUES ('s', 'k', '2024-03-01T15:00:00Z', 200, 'h1', NULL)"
        }
        "records" => {
            "INSERT INTO records (source, kind, external_id, entity, published_at, received_at, \
             available_at, backfilled, payload_sha256, content_sha256, fields_json) \
             VALUES ('s', 'headline', 'e1', 'AAPL', NULL, '2024-03-01T15:00:05Z', \
             '2024-03-01T15:00:05Z', 0, 'h1', 'c1', '{}')"
        }
        _ => unreachable!(),
    }
}

fn update_sql(table: &str) -> String {
    let col = match table {
        "payloads" => "source",
        "fetches" => "source",
        "records" => "entity",
        _ => unreachable!(),
    };
    format!("UPDATE {table} SET {col} = 'changed'")
}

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

// R-710
#[test]
fn the_pit_tables_exist_and_are_strict() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    drop(Store::open(&path).unwrap());
    let conn = rusqlite::Connection::open(&path).unwrap();
    for table in TABLES {
        let sql: String = conn
            .query_row(
                "SELECT sql FROM sqlite_master WHERE type = 'table' AND name = ?1",
                [table],
                |r| r.get(0),
            )
            .unwrap_or_else(|e| panic!("table {table} missing: {e}"));
        assert!(
            sql.trim_end().to_uppercase().ends_with("STRICT"),
            "{table} is not STRICT: {sql}"
        );
    }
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
}

// R-710 edge: a new in-memory store has the tables too.
#[test]
fn new_in_memory_store_has_the_pit_tables() {
    let store = Store::open_in_memory().unwrap();
    assert!(store.schema_version().unwrap() >= 7);
    for table in TABLES {
        store
            .execute_raw(&format!(
                "INSERT INTO {table} SELECT * FROM {table} WHERE 0"
            ))
            .unwrap_or_else(|e| panic!("table {table} missing: {e}"));
    }
}

// R-711 (S1-X13, S1-R65)
#[test]
fn every_pit_table_refuses_update_and_delete_and_keeps_its_row() {
    for table in TABLES {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.db");
        let store = Store::open(&path).unwrap();
        assert_eq!(store.execute_raw(insert_sql(table)).unwrap(), 1, "{table}");

        let want = format!("{table} is append-only");
        let err = store.execute_raw(&update_sql(table)).unwrap_err();
        assert!(err.to_string().contains(&want), "{table} update: {err}");
        let err = store
            .execute_raw(&format!("DELETE FROM {table}"))
            .unwrap_err();
        assert!(err.to_string().contains(&want), "{table} delete: {err}");
        drop(store);

        assert_eq!(count(&path, table), 1, "{table}");
        let conn = rusqlite::Connection::open(&path).unwrap();
        let changed: i64 = conn
            .query_row(
                &format!("SELECT COUNT(*) FROM {table} WHERE {} ", {
                    let u = update_sql(table);
                    let col = u.split(" SET ").nth(1).unwrap().split(' ').next().unwrap();
                    format!("{col} = 'changed'")
                }),
                [],
                |r| r.get(0),
            )
            .unwrap();
        assert_eq!(changed, 0, "{table}");
    }
}
