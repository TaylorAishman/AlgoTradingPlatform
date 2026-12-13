//! R-941: the document repository lists records without a document in `id` order for every
//! kind, returns every version and duplicate in `available_at` then `id` order, stores the
//! hash and the `available_at` as given, and refuses a document of an unknown record.
//! Cards: none; decision D-233.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{DocumentQuery, DocumentRow, NewDocument, NewRecord, RecordKind, RecordRow};

fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, h, m, s).unwrap()
}

fn record(kind: RecordKind, external_id: &str, received: DateTime<Utc>) -> NewRecord {
    NewRecord {
        source: "s".into(),
        kind,
        external_id: external_id.into(),
        entity: "AAPL".into(),
        published_at: None,
        received_at: received,
        payload_sha256: "p".into(),
        fields: BTreeMap::new(),
    }
}

/// A store with a headline (15:00), a filing (14:00) and a document record (14:30), in
/// that order; returns the ids of the three in that order.
fn store_with_records() -> (Store, [i64; 3]) {
    let store = Store::open_in_memory().unwrap();
    store
        .put_records(&[
            record(RecordKind::Headline, "h1", at(15, 0, 0)),
            record(RecordKind::Filing, "f1", at(14, 0, 0)),
            record(RecordKind::Document, "d1", at(14, 30, 0)),
        ])
        .unwrap();
    let rows = store.records_without_document(1).unwrap();
    assert_eq!(rows.len(), 3);
    (store, [rows[0].id, rows[1].id, rows[2].id])
}

fn doc<'a>(
    record_id: i64,
    version: u32,
    text: &'a str,
    available: DateTime<Utc>,
) -> NewDocument<'a> {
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

fn all_documents(store: &Store) -> Vec<DocumentRow> {
    store
        .documents_before(&DocumentQuery {
            cut: at(23, 0, 0),
            known_by: None,
        })
        .unwrap()
}

fn ids(rows: &[RecordRow]) -> Vec<i64> {
    rows.iter().map(|r| r.id).collect()
}

#[test]
fn records_without_document_are_in_id_order_for_every_kind() {
    let (store, [h, f, d]) = store_with_records();
    let listed = store.records_without_document(1).unwrap();
    assert_eq!(ids(&listed), vec![h, f, d]);
    assert_eq!(listed[0].kind, RecordKind::Headline);
    assert_eq!(listed[1].kind, RecordKind::Filing);
    assert_eq!(listed[2].kind, RecordKind::Document);
    assert!(h < f && f < d);
    assert!(store.put_document(&doc(f, 1, "x", at(14, 0, 0))).unwrap());
    assert_eq!(ids(&store.records_without_document(1).unwrap()), vec![h, d]);
    assert_eq!(
        ids(&store.records_without_document(2).unwrap()),
        vec![h, f, d]
    );
}

#[test]
fn documents_before_returns_every_version_and_duplicate_by_available_at_then_id() {
    let (store, [h, f, d]) = store_with_records();
    assert!(store.put_document(&doc(h, 1, "x1", at(15, 0, 0))).unwrap());
    assert!(store.put_document(&doc(f, 1, "x2", at(14, 0, 0))).unwrap());
    let x1 = all_documents(&store)
        .into_iter()
        .find(|r| r.text == "x1")
        .unwrap()
        .id;
    let mut x3 = doc(h, 2, "x3", at(15, 0, 0));
    x3.duplicate_of = Some(x1);
    assert!(store.put_document(&x3).unwrap());
    assert!(store.put_document(&doc(d, 1, "x4", at(15, 0, 0))).unwrap());
    let rows = all_documents(&store);
    let texts: Vec<&str> = rows.iter().map(|r| r.text.as_str()).collect();
    assert_eq!(texts, vec!["x2", "x1", "x3", "x4"]);
    assert_eq!(rows[2].duplicate_of, Some(x1));
    assert_eq!(rows[2].sanitizer_version, 2);
    assert_eq!(rows[1].sanitizer_version, 1);
}

#[test]
fn hash_and_available_at_are_stored_as_given() {
    let (store, [h, f, _d]) = store_with_records();
    assert!(store
        .put_document(&NewDocument {
            text_sha256: "not-a-hash",
            ..doc(h, 1, "abc", at(13, 0, 0))
        })
        .unwrap());
    assert!(store
        .put_document(&NewDocument {
            text_sha256: "",
            ..doc(f, 1, "", at(14, 0, 0))
        })
        .unwrap());
    let rows = all_documents(&store);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0].record_id, h);
    assert_eq!(rows[0].text, "abc");
    assert_eq!(rows[0].text_sha256, "not-a-hash");
    assert_eq!(rows[0].available_at, at(13, 0, 0));
    assert_eq!(rows[1].record_id, f);
    assert_eq!(rows[1].text, "");
    assert_eq!(rows[1].text_sha256, "");
}

#[test]
fn document_of_an_unknown_record_or_duplicate_is_refused_and_stores_nothing() {
    let (store, [h, f, d]) = store_with_records();
    let unknown_record = store.put_document(&doc(999, 1, "x", at(14, 0, 0)));
    assert!(matches!(unknown_record, Err(StoreError::Sql(_))));
    let mut bad_duplicate = doc(h, 1, "x", at(15, 0, 0));
    bad_duplicate.duplicate_of = Some(999);
    let unknown_duplicate = store.put_document(&bad_duplicate);
    assert!(matches!(unknown_duplicate, Err(StoreError::Sql(_))));
    assert!(all_documents(&store).is_empty());
    assert_eq!(
        ids(&store.records_without_document(1).unwrap()),
        vec![h, f, d]
    );
}

#[test]
fn document_types_derive_debug_clone_partial_eq_eq() {
    fn needs<T: std::fmt::Debug + Clone + PartialEq + Eq>() {}
    needs::<NewDocument>();
    needs::<DocumentRow>();
    needs::<DocumentQuery>();
}
