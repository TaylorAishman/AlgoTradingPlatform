//! R-721: `put_bundle` stores a bundle once under its hash; `bundles` lists
//! them with the body byte for byte. Cards: D-153, D-183.

use chrono::{DateTime, NaiveDate, Utc};
use pt_store::agent::NewBundle;
use pt_store::db::Store;

fn date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn at(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn bundle<'a>(sha: &'a str, agent: &'a str, session: &str, body: &'a [u8]) -> NewBundle<'a> {
    NewBundle {
        sha256: sha,
        agent_id: agent,
        session: date(session),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:00:00Z"),
        version: 1,
        body,
    }
}

#[test]
fn second_put_of_the_same_hash_returns_false_and_list_has_it_once() {
    let store = Store::open_in_memory().unwrap();
    let body = br#"{"a":1}"#;
    assert!(store
        .put_bundle(&bundle("h1", "agent-x", "2024-03-01", body))
        .unwrap());
    assert!(!store
        .put_bundle(&bundle("h1", "agent-x", "2024-03-01", body))
        .unwrap());
    let rows = store.bundles(None).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].sha256, "h1");
    assert_eq!(rows[0].agent_id, "agent-x");
    assert_eq!(rows[0].session, date("2024-03-01"));
    assert_eq!(rows[0].cut_at, at("2024-03-01T21:00:00Z"));
    assert_eq!(rows[0].created_at, at("2024-03-01T22:00:00Z"));
    assert_eq!(rows[0].version, 1);
    assert_eq!(rows[0].body, body.to_vec());
}

#[test]
fn body_bytes_that_are_not_text_come_back_unchanged() {
    let store = Store::open_in_memory().unwrap();
    let body: [u8; 3] = [0x00, 0xFF, 0x7B];
    assert!(store
        .put_bundle(&bundle("h2", "agent-x", "2024-03-01", &body))
        .unwrap());
    let rows = store.bundles(None).unwrap();
    assert_eq!(rows[0].body, vec![0x00, 0xFF, 0x7B]);
}

#[test]
fn bundles_filters_by_agent_and_orders_by_session() {
    let store = Store::open_in_memory().unwrap();
    for (sha, agent, session) in [
        ("h3", "agent-x", "2024-03-05"),
        ("h4", "agent-y", "2024-03-02"),
        ("h5", "agent-x", "2024-03-01"),
        ("h6", "agent-x", "2024-03-04"),
    ] {
        assert!(store
            .put_bundle(&bundle(sha, agent, session, b"{}"))
            .unwrap());
    }
    let rows = store.bundles(Some("agent-x")).unwrap();
    let got: Vec<(&str, NaiveDate)> = rows
        .iter()
        .map(|r| (r.sha256.as_str(), r.session))
        .collect();
    assert_eq!(
        got,
        vec![
            ("h5", date("2024-03-01")),
            ("h6", date("2024-03-04")),
            ("h3", date("2024-03-05")),
        ]
    );
    assert_eq!(store.bundles(None).unwrap().len(), 4);
    assert!(store.bundles(Some("agent-z")).unwrap().is_empty());
}

#[test]
fn file_store_body_column_is_blob_not_null() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("t.db");
    let store = Store::open(&path).unwrap();
    store
        .put_bundle(&bundle("h7", "agent-x", "2024-03-01", b"{}"))
        .unwrap();
    let conn = rusqlite::Connection::open(&path).unwrap();
    let (ty, notnull): (String, i64) = conn
        .query_row(
            "SELECT type, \"notnull\" FROM pragma_table_info('bundles') WHERE name = 'body'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(ty, "BLOB");
    assert_eq!(notnull, 1);
}
