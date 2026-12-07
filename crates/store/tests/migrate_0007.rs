//! R-710: migration 0007 creates the seven point-in-time tables, STRICT, and
//! keeps every stored row.
//! R-711: each of them refuses UPDATE and DELETE with `<table> is append-only`.
//! Cards: S1-X13, S1-R65 (store what was received, never overwrite it), D-135.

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
        "documents" => {
            "INSERT INTO documents (record_id, sanitizer_version, text, text_sha256, truncated, \
             duplicate_of, stale, available_at, computed_at) \
             VALUES (1, 1, 'hello', 't1', 0, NULL, NULL, '2024-03-01T15:00:05Z', \
             '2024-03-01T16:00:00Z')"
        }
        "features" => {
            "INSERT INTO features (entity, name, version, period, value, available_at, \
             computed_at, inputs_sha256) \
             VALUES ('AAPL', 'gpa', 1, '2022-09-30', 0.5, '2022-11-01T00:00:00Z', \
             '2024-03-01T16:00:00Z', 'i1')"
        }
        "universe_snapshots" => {
            "INSERT INTO universe_snapshots (date, symbol, kind, tradable) \
             VALUES ('2024-03-01', 'SPY', 'etf', 1)"
        }
        "text_models" => {
            "INSERT INTO text_models (name, version, fitted_through, params_json, body_json, \
             n_articles, created_at) \
             VALUES ('sestm', 1, '2024-01-31', '{}', '{}', 10, '2024-02-01T00:00:00Z')"
        }
        _ => unreachable!(),
    }
}

fn update_sql(table: &str) -> String {
    let col = match table {
        "payloads" => "source",
        "fetches" => "source",
        "records" => "entity",
        "documents" => "text",
        "features" => "entity",
        "universe_snapshots" => "symbol",
        "text_models" => "name",
        _ => unreachable!(),
    };
    format!("UPDATE {table} SET {col} = 'changed'")
}

fn count(path: &std::path::Path, table: &str) -> i64 {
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

// R-710 edge: the in-memory store's tables are STRICT too. `pragma_table_list`
// reports `strict = 1` for a STRICT table; the CHECK refuses any other value.
#[test]
fn new_in_memory_store_pit_tables_are_strict() {
    let store = Store::open_in_memory().unwrap();
    store
        .execute_raw("CREATE TEMP TABLE strict_seen (strict INTEGER NOT NULL CHECK (strict = 1))")
        .unwrap();
    for table in TABLES {
        let inserted = store
            .execute_raw(&format!(
                "INSERT INTO strict_seen SELECT strict FROM pragma_table_list \
                 WHERE schema = 'main' AND name = '{table}'"
            ))
            .unwrap_or_else(|e| panic!("{table} is not STRICT: {e}"));
        assert_eq!(inserted, 1, "table {table} missing");
    }
}

// R-711 (S1-X13, S1-R65)
#[test]
fn every_pit_table_refuses_update_and_delete_and_keeps_its_row() {
    for table in TABLES {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("store.db");
        let store = Store::open(&path).unwrap();
        if table == "documents" {
            // documents.record_id references records(id); foreign keys are ON.
            store.execute_raw(insert_sql("records")).unwrap();
        }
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
