//! R-715 (repeat side): an exact duplicate is counted and ignored, a changed field is a new
//! row, and a batch with an empty `external_id` is refused whole.
//! Cards: S1-R65 (a correction is a new row), D-134.
//! `records` is read through a `rusqlite::Connection`: no read function exists yet.

use std::collections::BTreeMap;

use chrono::{TimeZone, Utc};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{NewRecord, PutStats, RecordKind};
use rusqlite::Connection;
use tempfile::TempDir;

fn record(id: &str, title: &str) -> NewRecord {
    NewRecord {
        source: "s".into(),
        kind: RecordKind::Headline,
        external_id: id.into(),
        entity: "AAPL".into(),
        published_at: None,
        received_at: Utc.with_ymd_and_hms(2024, 3, 1, 15, 30, 0).unwrap(),
        payload_sha256: "p".into(),
        fields: BTreeMap::from([("title".to_string(), title.to_string())]),
    }
}

fn stats(inserted: usize, duplicates: usize) -> PutStats {
    PutStats {
        inserted,
        duplicates,
    }
}

/// `(external_id, fields_json)` of every stored row, in insertion order.
fn stored(path: &std::path::Path) -> Vec<(String, String)> {
    let conn = Connection::open(path).unwrap();
    let mut stmt = conn
        .prepare("SELECT external_id, fields_json FROM records ORDER BY id")
        .unwrap();
    let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap();
    rows.collect::<Result<_, _>>().unwrap()
}

fn open(dir: &TempDir) -> (Store, std::path::PathBuf) {
    let path = dir.path().join("pit.db");
    (Store::open(&path).unwrap(), path)
}

#[test]
fn putting_the_same_record_again_counts_a_duplicate_and_stores_nothing() {
    // R-715: "inserted 0, duplicates 1"
    let dir = TempDir::new().unwrap();
    let (store, path) = open(&dir);
    assert_eq!(store.put_records(&[record("1", "a")]).unwrap(), stats(1, 0));
    assert_eq!(store.put_records(&[record("1", "a")]).unwrap(), stats(0, 1));
    assert_eq!(stored(&path).len(), 1);
}

#[test]
fn a_repeat_inside_one_batch_is_counted_as_a_duplicate() {
    // R-715 (one id and equal fields collapse, R-772 to R-775)
    let dir = TempDir::new().unwrap();
    let (store, path) = open(&dir);
    let rows = [record("1", "a"), record("1", "a"), record("2", "b")];
    assert_eq!(store.put_records(&rows).unwrap(), stats(2, 1));
    assert_eq!(stored(&path).len(), 2);
}

#[test]
fn same_external_id_with_a_changed_field_is_inserted_as_a_new_row() {
    // R-715, S1-R65
    let dir = TempDir::new().unwrap();
    let (store, path) = open(&dir);
    store.put_records(&[record("1", "a")]).unwrap();
    assert_eq!(store.put_records(&[record("1", "b")]).unwrap(), stats(1, 0));
    assert_eq!(
        stored(&path),
        [
            ("1".to_string(), r#"{"title":"a"}"#.to_string()),
            ("1".to_string(), r#"{"title":"b"}"#.to_string()),
        ]
    );
}

#[test]
fn a_batch_with_an_empty_external_id_is_refused_and_stores_neither_row() {
    // R-715: second row has an empty external_id
    let dir = TempDir::new().unwrap();
    let (store, path) = open(&dir);
    let err = store
        .put_records(&[record("1", "a"), record("", "b")])
        .unwrap_err();
    assert!(matches!(err, StoreError::Invalid(_)), "got {err:?}");
    assert!(stored(&path).is_empty());
}
