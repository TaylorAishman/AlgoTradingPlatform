//! R-886: migration 0007 holds the foreign keys and CHECK constraints of
//! Arch 6.3 "Constraints" and no other.
//! Cards: data-storage (D-171, S1-X13).

use pt_store::db::Store;
use pt_store::error::StoreError;

fn seeded() -> Store {
    let s = Store::open_in_memory().expect("open");
    s.execute_raw(&record("'headline'", 0, "'h1'", "c1"))
        .expect("record");
    s.execute_raw(&document(1, 1, "NULL", 0, "NULL"))
        .expect("document");
    s
}

fn record(kind: &str, backfilled: i64, payload: &str, content: &str) -> String {
    format!(
        "INSERT INTO records (source, kind, external_id, entity, published_at, received_at, \
         available_at, backfilled, payload_sha256, content_sha256, fields_json) \
         VALUES ('s', {kind}, 'e1', 'AAPL', NULL, '2024-03-01T15:00:05Z', \
         '2024-03-01T15:00:05Z', {backfilled}, {payload}, '{content}', '{{}}')"
    )
}

fn document(record_id: i64, version: i64, dup: &str, truncated: i64, stale: &str) -> String {
    format!(
        "INSERT INTO documents (record_id, sanitizer_version, text, text_sha256, truncated, \
         duplicate_of, stale, available_at, computed_at) \
         VALUES ({record_id}, {version}, 'hello', 't1', {truncated}, {dup}, {stale}, \
         '2024-03-01T15:00:05Z', '2024-03-01T16:00:00Z')"
    )
}

fn universe(symbol: &str, kind: &str, tradable: i64) -> String {
    format!(
        "INSERT INTO universe_snapshots (date, symbol, kind, tradable) \
         VALUES ('2024-03-01', '{symbol}', '{kind}', {tradable})"
    )
}

fn fetch(status: i64, sha: &str) -> String {
    format!(
        "INSERT INTO fetches (source, request_key, started_at, status, sha256, error) \
         VALUES ('s', 'k', '2024-03-01T15:00:00Z', {status}, {sha}, NULL)"
    )
}

fn text_model(n: i64) -> String {
    format!(
        "INSERT INTO text_models (name, version, fitted_through, params_json, body_json, \
         n_articles, created_at) VALUES ('m', 1, '2024-03-01', '{{}}', '{{}}', {n}, \
         '2024-03-01T16:00:00Z')"
    )
}

const CHECK: &str = "CHECK constraint failed";
const FOREIGN_KEY: &str = "FOREIGN KEY constraint failed";

// Number of rows in `table`. The tables are append-only, so the rows are
// copied into a scratch table and the insert reports how many it copied.
fn row_count(s: &Store, table: &str) -> usize {
    s.execute_raw("CREATE TEMP TABLE IF NOT EXISTS row_probe (x INTEGER)")
        .expect("create probe");
    s.execute_raw("DELETE FROM temp.row_probe")
        .expect("clear probe");
    s.execute_raw(&format!("INSERT INTO temp.row_probe SELECT 1 FROM {table}"))
        .expect("count rows")
}

// R-886: the insert is refused by a constraint of `kind` and leaves the
// row count of `table` unchanged.
fn refused(s: &Store, table: &str, kind: &str, sql: &str) {
    let before = row_count(s, table);
    match s.execute_raw(sql) {
        Err(StoreError::Sql(msg)) => {
            assert!(msg.contains(kind), "expected {kind} in {msg:?} for: {sql}")
        }
        other => panic!("expected refusal of: {sql}, got {other:?}"),
    }
    assert_eq!(row_count(s, table), before, "row count changed by: {sql}");
}

fn accepted(s: &Store, sql: &str) {
    assert_eq!(s.execute_raw(sql).expect(sql), 1, "{sql}");
}

// R-886: unknown record_id refused.
#[test]
fn document_with_unknown_record_is_refused() {
    let s = seeded();
    refused(
        &s,
        "documents",
        FOREIGN_KEY,
        &document(99, 2, "NULL", 0, "NULL"),
    );
}

// R-886: unknown duplicate_of refused; known one accepted.
#[test]
fn document_duplicate_of_must_exist() {
    let s = seeded();
    refused(
        &s,
        "documents",
        FOREIGN_KEY,
        &document(1, 2, "99", 0, "NULL"),
    );
    accepted(&s, &document(1, 2, "1", 0, "NULL"));
}

// R-886: truncated and stale accept only 0/1; stale also NULL.
#[test]
fn document_flags_are_checked() {
    let s = seeded();
    refused(&s, "documents", CHECK, &document(1, 2, "NULL", -1, "NULL"));
    refused(&s, "documents", CHECK, &document(1, 2, "NULL", 2, "NULL"));
    refused(&s, "documents", CHECK, &document(1, 2, "NULL", 0, "-1"));
    refused(&s, "documents", CHECK, &document(1, 2, "NULL", 0, "2"));
    accepted(&s, &document(1, 3, "NULL", 0, "NULL"));
    accepted(&s, &document(1, 4, "NULL", 0, "0"));
    accepted(&s, &document(1, 5, "NULL", 0, "1"));
    accepted(&s, &document(1, 6, "NULL", 1, "NULL"));
}

// R-886: records.backfilled accepts only 0/1; kind 'other' and unknown
// payload accepted.
#[test]
fn record_constraints() {
    let s = Store::open_in_memory().expect("open");
    refused(
        &s,
        "records",
        CHECK,
        &record("'headline'", -1, "'h1'", "c1"),
    );
    refused(&s, "records", CHECK, &record("'headline'", 2, "'h1'", "c1"));
    accepted(&s, &record("'other'", 0, "'nopayload'", "c2"));
    accepted(&s, &record("'headline'", 1, "'h1'", "c3"));
}

// R-886: universe_snapshots checks; tradable accepts only 0/1.
#[test]
fn universe_constraints() {
    let s = Store::open_in_memory().expect("open");
    refused(&s, "universe_snapshots", CHECK, &universe("SPY", "etf", -1));
    refused(&s, "universe_snapshots", CHECK, &universe("SPY", "etf", 2));
    refused(&s, "universe_snapshots", CHECK, &universe("SPY", "bond", 1));
    accepted(&s, &universe("SPY", "etf", 1));
    accepted(&s, &universe("QQQ", "etf", 0));
}

// R-886: fetches status -1 refused; status 0 and unknown sha256 accepted.
#[test]
fn fetch_constraints() {
    let s = Store::open_in_memory().expect("open");
    refused(&s, "fetches", CHECK, &fetch(-1, "NULL"));
    accepted(&s, &fetch(0, "'nopayload'"));
}

// R-886: text_models.n_articles -1 refused.
#[test]
fn text_model_n_articles_not_negative() {
    let s = Store::open_in_memory().expect("open");
    refused(&s, "text_models", CHECK, &text_model(-1));
    accepted(&s, &text_model(0));
}
