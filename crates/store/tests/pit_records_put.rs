//! R-715 (put side): `put_records` computes `available_at`, `backfilled`, `content_sha256`
//! and `fields_json`. Repeats and empty `external_id` are D67, not here.
//! Cards: S1-R65 (a correction is a new row), S65-X02 (strictly before the cut), D-134
//! (backfilled = published before the source's first fetch started).
//! `records` is read through a `rusqlite::Connection`: no read function exists yet.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{FetchLog, NewRecord, PutStats, RecordKind};
use rusqlite::Connection;
use tempfile::TempDir;

type Stored = (String, i64, String, String);

fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, h, m, s).unwrap()
}

/// A file store whose source `s` first fetched at 2024-03-01T15:00:00Z.
fn fetched_store(dir: &TempDir) -> (Store, std::path::PathBuf) {
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    let fetch = FetchLog {
        source: "s",
        request_key: "k",
        started_at: at(15, 0, 0),
        status: 200,
        sha256: None,
        error: None,
    };
    store.log_fetch(&fetch).unwrap();
    (store, path)
}

fn record(
    id: &str,
    published_at: Option<DateTime<Utc>>,
    received_at: DateTime<Utc>,
    fields: &[(&str, &str)],
) -> NewRecord {
    NewRecord {
        source: "s".into(),
        kind: RecordKind::Headline,
        external_id: id.into(),
        entity: "AAPL".into(),
        published_at,
        received_at,
        payload_sha256: "p".into(),
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// `(available_at, backfilled, content_sha256, fields_json)` of every row, by id.
fn stored(path: &std::path::Path) -> Vec<Stored> {
    let conn = Connection::open(path).unwrap();
    let mut stmt = conn
        .prepare(
            "SELECT available_at, backfilled, content_sha256, fields_json FROM records ORDER BY id",
        )
        .unwrap();
    let rows = stmt
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))
        .unwrap();
    rows.collect::<Result<_, _>>().unwrap()
}

fn put_one(row: NewRecord) -> Stored {
    let dir = TempDir::new().unwrap();
    let (store, path) = fetched_store(&dir);
    store.put_records(&[row]).unwrap();
    stored(&path).remove(0)
}

#[test]
fn record_published_before_the_first_fetch_is_available_at_receipt_and_backfilled() {
    // R-715, D-134
    let row = put_one(record("1", Some(at(14, 0, 0)), at(15, 0, 5), &[]));
    assert_eq!(row.0, "2024-03-01T15:00:05.000000000Z");
    assert_eq!(row.1, 1);
}

#[test]
fn record_published_after_receipt_is_available_at_publication_and_not_backfilled() {
    // R-715, S65-X02
    let row = put_one(record("1", Some(at(16, 0, 0)), at(15, 30, 0), &[]));
    assert_eq!(row.0, "2024-03-01T16:00:00.000000000Z");
    assert_eq!(row.1, 0);
}

#[test]
fn record_without_published_at_is_available_at_receipt_and_not_backfilled() {
    // R-715 edge case: NULL published_at
    let row = put_one(record("1", None, at(15, 30, 0), &[]));
    assert_eq!(row.0, "2024-03-01T15:30:00.000000000Z");
    assert_eq!(row.1, 0);
}

#[test]
fn equal_published_and_received_instants_give_that_instant() {
    // R-715 edge case: equal instants
    let row = put_one(record("1", Some(at(15, 30, 0)), at(15, 30, 0), &[]));
    assert_eq!(row.0, "2024-03-01T15:30:00.000000000Z");
    assert_eq!(row.1, 0);
}

#[test]
fn content_sha256_is_the_hash_of_the_key_ordered_compact_json_of_fields() {
    // R-715; canonical JSON per Arch 6 (keys in byte order, no whitespace)
    let dir = TempDir::new().unwrap();
    let (store, path) = fetched_store(&dir);
    let rows = [
        record("1", None, at(15, 1, 0), &[("b", "2"), ("a", "1")]),
        record("2", None, at(15, 1, 0), &[("a", "1"), ("b", "3")]),
        record("3", None, at(15, 1, 0), &[]),
    ];
    let stats = store.put_records(&rows).unwrap();
    assert_eq!(
        stats,
        PutStats {
            inserted: 3,
            duplicates: 0
        }
    );
    let got = stored(&path);
    let texts_and_hashes: Vec<(&str, &str)> =
        got.iter().map(|r| (r.3.as_str(), r.2.as_str())).collect();
    assert_eq!(
        texts_and_hashes,
        [
            (
                r#"{"a":"1","b":"2"}"#,
                "21f76dfbfe6dfe21f762080ef484112cf2952974cef30741fd1931e1c6d92112"
            ),
            (
                r#"{"a":"1","b":"3"}"#,
                "3e9c2af6223465737521faef07f2af896ab12a1e5b0b8cbc41f47bdcee98b8ad"
            ),
            (
                "{}",
                "44136fa355b3678a1146ad16f7e8649e94fb4fc21fe77e8310c060f61caaff8a"
            ),
        ]
    );
}

#[test]
fn quotes_and_line_feeds_in_a_field_are_escaped_in_fields_json() {
    // R-715 edge case: quotes and line feeds
    let row = put_one(record("1", None, at(15, 1, 0), &[("t", "say \"hi\"\nbye")]));
    assert_eq!(row.3, r#"{"t":"say \"hi\"\nbye"}"#);
}

#[test]
fn empty_batch_returns_zero_inserted_and_zero_duplicates() {
    // R-715 edge case: empty batch
    let dir = TempDir::new().unwrap();
    let (store, path) = fetched_store(&dir);
    let stats = store.put_records(&[]).unwrap();
    assert_eq!(
        stats,
        PutStats {
            inserted: 0,
            duplicates: 0
        }
    );
    assert!(stored(&path).is_empty());
}

#[test]
fn backfilled_compares_to_the_earliest_fetch_of_the_record_source_only() {
    // R-715, D-134: s fetched at 15:00 and 17:00, another source at 13:00
    let dir = TempDir::new().unwrap();
    let (store, path) = fetched_store(&dir);
    for (source, started_at) in [("s", at(17, 0, 0)), ("o", at(13, 0, 0))] {
        let fetch = FetchLog {
            source,
            request_key: "k",
            started_at,
            status: 200,
            sha256: None,
            error: None,
        };
        store.log_fetch(&fetch).unwrap();
    }
    let rows = [
        record("1", Some(at(12, 0, 0)), at(18, 0, 0), &[]),
        record("2", Some(at(14, 0, 0)), at(18, 0, 0), &[]),
        record("3", Some(at(16, 0, 0)), at(18, 0, 0), &[]),
    ];
    store.put_records(&rows).unwrap();
    let backfilled: Vec<i64> = stored(&path).iter().map(|r| r.1).collect();
    assert_eq!(backfilled, [1, 1, 0]);
}
