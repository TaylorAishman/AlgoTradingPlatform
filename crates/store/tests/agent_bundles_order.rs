//! R-902 (D-191): `bundles` orders every list by `session` then `sha256`,
//! keeps nanosecond instants, and returns `Codec` for a stored version
//! outside `u32`.

use chrono::{DateTime, NaiveDate, Utc};
use pt_store::agent::NewBundle;
use pt_store::db::Store;
use pt_store::error::StoreError;
use rusqlite::Connection;
use tempfile::TempDir;

fn date(s: &str) -> NaiveDate {
    NaiveDate::parse_from_str(s, "%Y-%m-%d").unwrap()
}

fn at(s: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(s).unwrap().with_timezone(&Utc)
}

fn put(store: &Store, sha: &str, agent: &str, session: &str, version: u32) {
    let b = NewBundle {
        sha256: sha,
        agent_id: agent,
        session: date(session),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T21:05:00.123456789Z"),
        version,
        body: b"{}",
    };
    assert!(store.put_bundle(&b).unwrap());
}

fn shas(store: &Store, agent: Option<&str>) -> Vec<String> {
    store
        .bundles(agent)
        .unwrap()
        .into_iter()
        .map(|r| r.sha256)
        .collect()
}

fn names(v: &[&str]) -> Vec<String> {
    v.iter().map(|s| (*s).to_string()).collect()
}

fn filled() -> (TempDir, std::path::PathBuf, Store) {
    let dir = TempDir::new().unwrap();
    let path = dir.path().join("store.db");
    let store = Store::open(&path).unwrap();
    put(&store, "h3", "agent-y", "2024-03-04", 1);
    put(&store, "h2", "agent-x", "2024-03-01", 1);
    put(&store, "h1", "agent-y", "2024-03-01", 4_294_967_295);
    put(&store, "h0", "agent-x", "2024-03-05", 0);
    (dir, path, store)
}

fn insert_raw(path: &std::path::Path, sha: &str, agent: &str, version: i64) {
    let conn = Connection::open(path).unwrap();
    conn.execute(
        "INSERT INTO bundles (sha256, agent_id, session, cut_at, created_at, version, body)
         VALUES (?1, ?2, '2024-03-02', '2024-03-01T21:00:00.000000000Z',
                 '2024-03-01T21:05:00.123456789Z', ?3, x'7b7d')",
        rusqlite::params![sha, agent, version],
    )
    .unwrap();
}

#[test]
fn lists_are_ordered_by_session_then_hash_for_one_agent_and_all() {
    // R-902, D-191
    let (_dir, _path, store) = filled();
    assert_eq!(shas(&store, None), names(&["h1", "h2", "h3", "h0"]));
    assert_eq!(shas(&store, Some("agent-y")), names(&["h1", "h3"]));
    assert_eq!(shas(&store, Some("agent-x")), names(&["h2", "h0"]));
}

#[test]
fn nanosecond_created_at_and_max_u32_version_round_trip() {
    // R-902, D-191
    let (_dir, _path, store) = filled();
    let rows = store.bundles(None).unwrap();
    assert_eq!(rows.len(), 4);
    for r in &rows {
        assert_eq!(r.created_at, at("2024-03-01T21:05:00.123456789Z"));
        assert_eq!(r.cut_at, at("2024-03-01T21:00:00Z"));
    }
    let versions: Vec<u32> = rows.iter().map(|r| r.version).collect();
    assert_eq!(versions, vec![4_294_967_295, 1, 1, 0]);
}

#[test]
fn stored_text_has_nine_fractional_digits() {
    // R-902, D-191
    let (_dir, path, store) = filled();
    let conn = Connection::open(&path).unwrap();
    let (cut, created): (String, String) = conn
        .query_row(
            "SELECT cut_at, created_at FROM bundles WHERE sha256 = 'h2'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(cut, "2024-03-01T21:00:00.000000000Z");
    assert_eq!(created, "2024-03-01T21:05:00.123456789Z");
    drop(store);
}

#[test]
fn negative_stored_version_gives_codec_only_for_queries_that_read_it() {
    // R-902, D-191
    let (_dir, path, store) = filled();
    insert_raw(&path, "hz", "agent-z", -1);
    assert!(matches!(
        store.bundles(Some("agent-z")),
        Err(StoreError::Codec(_))
    ));
    assert!(matches!(store.bundles(None), Err(StoreError::Codec(_))));
    assert_eq!(
        shas(&store, Some("agent-x")),
        names(&["h2", "h0"]),
        "a bad row fails only the queries that read it"
    );
}

#[test]
fn version_above_u32_gives_codec_only_for_queries_that_read_it() {
    // R-902, D-191
    let (_dir, path, store) = filled();
    insert_raw(&path, "hw", "agent-w", 4_294_967_296);
    assert!(matches!(
        store.bundles(Some("agent-w")),
        Err(StoreError::Codec(_))
    ));
    assert!(matches!(store.bundles(None), Err(StoreError::Codec(_))));
    assert_eq!(shas(&store, Some("agent-x")).len(), 2);
}
