//! R-717: `put_document` stores one document per record and sanitiser version;
//! `documents_before` applies the strict cut on `available_at` and `known_by` on `computed_at`.
//! Cards: none (Refs: codec.rs only); decisions D-135, D-133 (strict cut).
//! The shapes of `NewDocument`, `DocumentRow` and `DocumentQuery` are not given in
//! architecture 6.3 beyond the column list; they follow the one-field-per-column rule (D-191).

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{DocumentQuery, DocumentRow, NewDocument, NewRecord, RecordKind, RecordQuery};
use tempfile::TempDir;

fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, h, m, s).unwrap()
}

fn store_with_record() -> (TempDir, Store, i64) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    let rec = NewRecord {
        source: "s".into(),
        kind: RecordKind::Headline,
        external_id: "h1".into(),
        entity: "AAPL".into(),
        published_at: Some(at(14, 0, 0)),
        received_at: at(14, 0, 0),
        payload_sha256: "p".into(),
        fields: BTreeMap::new(),
    };
    store.put_records(&[rec]).unwrap();
    let q = RecordQuery {
        kind: RecordKind::Headline,
        entity: None,
        cut: at(23, 0, 0),
        available_from: None,
        limit: 10,
    };
    let rows = store.records_before(&q).unwrap();
    assert_eq!(rows.len(), 1);
    let id = rows[0].id;
    (dir, store, id)
}

fn doc(record_id: i64, version: u32, text: &str, available: DateTime<Utc>) -> NewDocument<'_> {
    NewDocument {
        record_id,
        sanitizer_version: version,
        text,
        text_sha256: "t",
        truncated: false,
        duplicate_of: None,
        stale: None,
        available_at: available,
        computed_at: at(16, 0, 0),
    }
}

fn query(cut: DateTime<Utc>, known_by: Option<DateTime<Utc>>) -> DocumentQuery {
    DocumentQuery { cut, known_by }
}

#[test]
fn second_put_for_same_record_and_version_returns_false() {
    let (_d, store, id) = store_with_record();
    assert!(store
        .put_document(&doc(id, 1, "first", at(14, 0, 0)))
        .unwrap());
    assert!(!store
        .put_document(&doc(id, 1, "second", at(14, 0, 0)))
        .unwrap());
    let rows = store.documents_before(&query(at(23, 0, 0), None)).unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].text, "first");
}

#[test]
fn known_by_applies_to_computed_at_to_the_second() {
    let (_d, store, id) = store_with_record();
    store.put_document(&doc(id, 1, "x", at(14, 0, 0))).unwrap();
    let cut = at(23, 0, 0);
    let t2 = at(16, 0, 0);
    assert_eq!(store.documents_before(&query(cut, None)).unwrap().len(), 1);
    assert_eq!(
        store.documents_before(&query(cut, Some(t2))).unwrap().len(),
        1
    );
    let before = at(15, 59, 59);
    assert!(store
        .documents_before(&query(cut, Some(before)))
        .unwrap()
        .is_empty());
}

#[test]
fn document_available_at_the_cut_is_not_returned() {
    let (_d, store, id) = store_with_record();
    store.put_document(&doc(id, 1, "x", at(14, 0, 0))).unwrap();
    assert!(store
        .documents_before(&query(at(14, 0, 0), None))
        .unwrap()
        .is_empty());
    assert_eq!(
        store
            .documents_before(&query(at(14, 0, 1), None))
            .unwrap()
            .len(),
        1
    );
}

#[test]
fn records_without_document_lists_until_stored_and_again_for_version_2() {
    let (_d, store, id) = store_with_record();
    let listed = store.records_without_document(1).unwrap();
    assert_eq!(listed.len(), 1);
    assert_eq!(listed[0].id, id);
    store.put_document(&doc(id, 1, "x", at(14, 0, 0))).unwrap();
    assert!(store.records_without_document(1).unwrap().is_empty());
    let v2 = store.records_without_document(2).unwrap();
    assert_eq!(v2.len(), 1);
    assert_eq!(v2[0].id, id);
}

#[test]
fn two_versions_of_one_record_are_both_stored() {
    let (_d, store, id) = store_with_record();
    assert!(store.put_document(&doc(id, 1, "a", at(14, 0, 0))).unwrap());
    assert!(store.put_document(&doc(id, 2, "b", at(14, 0, 0))).unwrap());
    let rows = store.documents_before(&query(at(23, 0, 0), None)).unwrap();
    assert_eq!(rows.len(), 2);
}

#[test]
fn unicode_text_round_trips() {
    let (_d, store, id) = store_with_record();
    let text = "Caf\u{e9} \u{4e2d}\u{6587} \u{1f600} \u{202e}end";
    store.put_document(&doc(id, 1, text, at(14, 0, 0))).unwrap();
    let rows = store.documents_before(&query(at(23, 0, 0), None)).unwrap();
    assert_eq!(rows[0].text, text);
}

#[test]
fn empty_store_has_no_documents_and_no_records_without_one() {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    assert!(store.records_without_document(1).unwrap().is_empty());
    assert!(store
        .documents_before(&query(at(23, 0, 0), None))
        .unwrap()
        .is_empty());
}

fn at_ms(h: u32, m: u32, s: u32, ms: u32) -> DateTime<Utc> {
    at(h, m, s) + chrono::Duration::milliseconds(i64::from(ms))
}

#[test]
fn every_document_field_round_trips() {
    let (_d, store, id) = store_with_record();
    assert!(
        id != 7 && id != 9,
        "record id must differ from the versions"
    );
    let first = NewDocument {
        record_id: id,
        sanitizer_version: 7,
        text: "first text",
        text_sha256: "sha-first",
        truncated: true,
        duplicate_of: None,
        stale: Some(true),
        available_at: at_ms(14, 0, 0, 250),
        computed_at: at_ms(15, 30, 0, 125),
    };
    assert!(store.put_document(&first).unwrap());
    let rows = store.documents_before(&query(at(23, 0, 0), None)).unwrap();
    assert_eq!(rows.len(), 1);
    let first_id = rows[0].id;
    let second = NewDocument {
        record_id: id,
        sanitizer_version: 9,
        text: "second text",
        text_sha256: "sha-second",
        truncated: false,
        duplicate_of: Some(first_id),
        stale: Some(false),
        available_at: at_ms(14, 0, 0, 750),
        computed_at: at_ms(15, 30, 0, 500),
    };
    assert!(store.put_document(&second).unwrap());
    let rows = store.documents_before(&query(at(23, 0, 0), None)).unwrap();
    assert_eq!(rows.len(), 2);
    assert_ne!(rows[1].id, first_id);
    assert_eq!(
        rows[0],
        DocumentRow {
            id: first_id,
            record_id: id,
            sanitizer_version: 7,
            text: "first text".into(),
            text_sha256: "sha-first".into(),
            truncated: true,
            duplicate_of: None,
            stale: Some(true),
            available_at: at_ms(14, 0, 0, 250),
            computed_at: at_ms(15, 30, 0, 125),
        }
    );
    assert_eq!(
        rows[1],
        DocumentRow {
            id: rows[1].id,
            record_id: id,
            sanitizer_version: 9,
            text: "second text".into(),
            text_sha256: "sha-second".into(),
            truncated: false,
            duplicate_of: Some(first_id),
            stale: Some(false),
            available_at: at_ms(14, 0, 0, 750),
            computed_at: at_ms(15, 30, 0, 500),
        }
    );
}
