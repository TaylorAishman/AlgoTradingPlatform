//! R-712: migration 0008 creates `bundles`, `model_calls` and `proposals`,
//! STRICT and append-only; a version-6 file store opens at version 8.
//! Cards: D-157, S1-X13 (store what was received, never overwrite it).

use std::path::Path;

use pt_store::db::Store;

const TABLES: [&str; 3] = ["bundles", "model_calls", "proposals"];

/// SQL literal for `bundles.body`, whichever of BLOB or TEXT the column is
/// (Arch 5.1 does not say; STRICT refuses the other type).
fn body_literal(conn: &rusqlite::Connection) -> &'static str {
    let ty: String = conn
        .query_row(
            "SELECT type FROM pragma_table_info('bundles') WHERE name = 'body'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    if ty.eq_ignore_ascii_case("BLOB") {
        "x'7b2261223a317d'"
    } else {
        "'{\"a\":1}'"
    }
}

fn insert_sql(table: &str, body: &str) -> String {
    match table {
        "bundles" => format!(
            "INSERT INTO bundles (sha256, agent_id, session, cut_at, created_at, version, body) \
             VALUES ('b1', 'agent-x', '2024-03-01', '2024-03-01T14:30:00Z', \
             '2024-03-01T15:00:00Z', 1, {body})"
        ),
        "model_calls" => "INSERT INTO model_calls (agent_id, session, seed, turn, bundle_sha256, \
             prompt_sha256, request_json, response_json, status, prompt_tokens, \
             completion_tokens, latency_ms, created_at) \
             VALUES ('agent-x', '2024-03-01', 1, 0, 'b1', 'p1', '{}', NULL, 'timeout', 10, 0, 5, \
             '2024-03-01T15:00:00Z')"
            .to_string(),
        "proposals" => "INSERT INTO proposals (agent_id, session, seed, bundle_sha256, status, \
             reason, allocation_json, allocatable_json, created_at) \
             VALUES ('agent-x', '2024-03-01', 1, 'b1', 'valid', NULL, '{}', '[]', \
             '2024-03-01T15:00:00Z')"
            .to_string(),
        _ => unreachable!(),
    }
}

fn changed_column(table: &str) -> &'static str {
    match table {
        "bundles" | "model_calls" | "proposals" => "agent_id",
        _ => unreachable!(),
    }
}

fn count(path: &Path, sql: &str) -> i64 {
    let conn = rusqlite::Connection::open(path).unwrap();
    conn.query_row(sql, [], |r| r.get(0)).unwrap()
}

// R-712: the store lists the three tables, STRICT.
#[test]
fn the_agent_tables_exist_and_are_strict() {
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

// R-712: schema_version() == 8 for a new store.
#[test]
fn new_in_memory_store_is_at_version_8() {
    let store = Store::open_in_memory().unwrap();
    assert_eq!(store.schema_version().unwrap(), 8);
}

// R-712 (D-157, S1-X13): UPDATE and DELETE return `<table> is append-only`
// and the row is unchanged.
#[test]
fn every_agent_table_refuses_update_and_delete_and_keeps_its_row() {
    for table in TABLES {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.db");
        let store = Store::open(&path).unwrap();
        let body = body_literal(&rusqlite::Connection::open(&path).unwrap());
        assert_eq!(
            store.execute_raw(&insert_sql(table, body)).unwrap(),
            1,
            "{table}"
        );

        let col = changed_column(table);
        let want = format!("{table} is append-only");
        let err = store
            .execute_raw(&format!("UPDATE {table} SET {col} = 'changed'"))
            .unwrap_err();
        assert!(err.to_string().contains(&want), "{table} update: {err}");
        let err = store
            .execute_raw(&format!("DELETE FROM {table}"))
            .unwrap_err();
        assert!(err.to_string().contains(&want), "{table} delete: {err}");
        drop(store);

        assert_eq!(count(&path, &format!("SELECT COUNT(*) FROM {table}")), 1);
        assert_eq!(
            count(
                &path,
                &format!("SELECT COUNT(*) FROM {table} WHERE {col} = 'changed'")
            ),
            0,
            "{table}"
        );
    }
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

// R-712: a v6 file store opens at version 8, keeps its bar and has the three
// tables empty; a second open changes nothing.
#[test]
fn version_6_file_store_opens_at_version_8_with_empty_agent_tables() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    write_v6(&path);

    let store = Store::open(&path).expect("open version-6 database");
    assert_eq!(store.schema_version().unwrap(), 8);
    drop(store);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM bars"), 1);
    for table in TABLES {
        assert_eq!(count(&path, &format!("SELECT COUNT(*) FROM {table}")), 0);
    }

    let again = Store::open(&path).unwrap();
    assert_eq!(again.schema_version().unwrap(), 8);
    drop(again);
    assert_eq!(count(&path, "PRAGMA user_version"), 8);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM bars"), 1);
}

/// A `model_calls` insert with the given turn, status, response, token counts
/// and latency; its `bundle_sha256` names no stored bundle.
fn model_call_sql(
    turn: i64,
    status: &str,
    response: &str,
    prompt_tokens: i64,
    completion_tokens: i64,
    latency_ms: i64,
) -> String {
    format!(
        "INSERT INTO model_calls (agent_id, session, seed, turn, bundle_sha256, \
         prompt_sha256, request_json, response_json, status, prompt_tokens, \
         completion_tokens, latency_ms, created_at) \
         VALUES ('agent-x', '2024-03-01', 1, {turn}, 'no-such-bundle', 'p1', '{{}}', \
         {response}, '{status}', {prompt_tokens}, {completion_tokens}, {latency_ms}, \
         '2024-03-01T15:00:00Z')"
    )
}

/// A `proposals` insert with the given seed, status, reason and allocation;
/// its `bundle_sha256` names no stored bundle.
fn proposal_sql(seed: i64, status: &str, reason: &str, allocation: &str) -> String {
    format!(
        "INSERT INTO proposals (agent_id, session, seed, bundle_sha256, status, \
         reason, allocation_json, allocatable_json, created_at) \
         VALUES ('agent-x', '2024-03-01', {seed}, 'no-such-bundle', '{status}', \
         {reason}, {allocation}, '[]', '2024-03-01T15:00:00Z')"
    )
}

/// Asserts that `sql` is refused by `execute_raw` and leaves the row count of
/// `table` unchanged.
fn assert_refused(store: &Store, path: &Path, table: &str, sql: &str) {
    let count_sql = format!("SELECT COUNT(*) FROM {table}");
    let before = count(path, &count_sql);
    assert!(store.execute_raw(sql).is_err(), "accepted: {sql}");
    assert_eq!(count(path, &count_sql), before, "row added by: {sql}");
}

// R-712 (Arch 6.3 "Constraints", D-171): a `model_calls` status outside the
// listed values and a negative turn, token count or latency are refused.
#[test]
fn model_calls_refuses_an_unlisted_status_and_negative_counts() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let store = Store::open(&path).unwrap();
    let refused = [
        model_call_sql(0, "done", "NULL", 10, 0, 5),
        model_call_sql(-1, "ok", "NULL", 10, 0, 5),
        model_call_sql(0, "ok", "NULL", -1, 0, 5),
        model_call_sql(0, "ok", "NULL", 10, -1, 5),
        model_call_sql(0, "ok", "NULL", 10, 0, -1),
    ];
    for sql in &refused {
        assert_refused(&store, &path, "model_calls", sql);
    }
    assert_eq!(count(&path, "SELECT COUNT(*) FROM model_calls"), 0);
}

// R-712 (D-171): each listed `model_calls` status is accepted, with NULL and
// non-NULL `response_json`, zero counts, and a bundle hash that names no
// stored bundle (no foreign key).
#[test]
fn model_calls_accepts_each_listed_status_null_response_and_unknown_bundle() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let store = Store::open(&path).unwrap();
    for status in ["ok", "http_error", "timeout", "malformed"] {
        let sql = model_call_sql(0, status, "NULL", 0, 0, 0);
        assert_eq!(store.execute_raw(&sql).unwrap(), 1, "{status}");
    }
    let sql = model_call_sql(1, "ok", "'{}'", 10, 3, 5);
    assert_eq!(store.execute_raw(&sql).unwrap(), 1);
    drop(store);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM model_calls"), 5);
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM model_calls WHERE response_json IS NULL"
        ),
        4
    );
    assert_eq!(count(&path, "SELECT COUNT(*) FROM bundles"), 0);
}

// R-712 (D-171): a `proposals` status outside the listed values is refused.
#[test]
fn proposals_refuses_an_unlisted_status() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let store = Store::open(&path).unwrap();
    assert_refused(
        &store,
        &path,
        "proposals",
        &proposal_sql(1, "ok", "NULL", "'{}'"),
    );
    assert_eq!(count(&path, "SELECT COUNT(*) FROM proposals"), 0);
}

// R-712 (D-171): each listed `proposals` status is accepted; `reason` and
// `allocation_json` accept NULL; the bundle hash names no stored bundle.
#[test]
fn proposals_accepts_each_listed_status_nulls_and_unknown_bundle() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("store.db");
    let store = Store::open(&path).unwrap();
    let accepted = [
        proposal_sql(1, "valid", "NULL", "'{}'"),
        proposal_sql(2, "invalid", "'bad weights'", "NULL"),
        proposal_sql(3, "error", "NULL", "NULL"),
    ];
    for sql in &accepted {
        assert_eq!(store.execute_raw(sql).unwrap(), 1, "{sql}");
    }
    drop(store);
    assert_eq!(count(&path, "SELECT COUNT(*) FROM proposals"), 3);
    assert_eq!(
        count(&path, "SELECT COUNT(*) FROM proposals WHERE reason IS NULL"),
        2
    );
    assert_eq!(
        count(
            &path,
            "SELECT COUNT(*) FROM proposals WHERE allocation_json IS NULL"
        ),
        2
    );
    assert_eq!(count(&path, "SELECT COUNT(*) FROM bundles"), 0);
}
