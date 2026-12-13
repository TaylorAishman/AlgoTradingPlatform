//! R-940: the window and ordering of `documents_of`: `cut` is exclusive and `available_from`
//! inclusive on the document's `available_at`, `known_by` applies to `computed_at`, and rows
//! are ascending by `available_at` then `id`. Cards: none; decisions D-232, D-133, S65-X02.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{
    DocumentQuery, DocumentRow, DocumentScope, NewDocument, NewRecord, RecordKind, RecordQuery,
    ScopedDocument,
};
use tempfile::TempDir;

fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, h, m, s).unwrap()
}

fn nano(t: DateTime<Utc>) -> DateTime<Utc> {
    t + Duration::nanoseconds(1)
}

fn record(
    kind: RecordKind,
    entity: &str,
    external_id: &str,
    received: DateTime<Utc>,
    fields: &[(&str, &str)],
) -> NewRecord {
    NewRecord {
        source: "s".into(),
        kind,
        external_id: external_id.into(),
        entity: entity.into(),
        published_at: None,
        received_at: received,
        payload_sha256: "p".into(),
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

struct Fixture {
    _dir: TempDir,
    store: Store,
    h1: i64,
    h2: i64,
}

fn record_id(store: &Store, kind: RecordKind) -> i64 {
    let q = RecordQuery {
        kind,
        entity: None,
        cut: at(23, 0, 0),
        available_from: None,
        limit: 10,
    };
    let rows = store.records_before(&q).unwrap();
    rows[0].id
}

fn doc(
    record_id: i64,
    version: u32,
    available: DateTime<Utc>,
    computed: DateTime<Utc>,
    duplicate_of: Option<i64>,
) -> NewDocument<'static> {
    NewDocument {
        record_id,
        sanitizer_version: version,
        text: "text",
        text_sha256: "t",
        truncated: false,
        duplicate_of,
        stale: None,
        available_at: available,
        computed_at: computed,
    }
}

fn empty_store() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    (dir, store)
}

/// Records h1, h2, f1, b1 and documents d1 (h1), d2 (h2), d3 (b1); d1 available at
/// `d1_available`, d2 computed at `d2_computed`.
fn fixture(d1_available: DateTime<Utc>, d2_computed: DateTime<Utc>) -> Fixture {
    let (dir, store) = empty_store();
    store
        .put_records(&[
            record(
                RecordKind::Headline,
                "AAPL",
                "h1",
                at(14, 0, 0),
                &[("symbols", "AAPL")],
            ),
            record(RecordKind::Headline, "MSFT", "h2", at(15, 0, 0), &[]),
            record(RecordKind::Filing, "AAPL", "f1", at(14, 30, 0), &[]),
            record(RecordKind::Document, "AAPL", "f1", at(14, 30, 0), &[]),
        ])
        .unwrap();
    let h1 = record_id(&store, RecordKind::Headline);
    let q = RecordQuery {
        kind: RecordKind::Headline,
        entity: Some("MSFT"),
        cut: at(23, 0, 0),
        available_from: None,
        limit: 10,
    };
    let h2 = store.records_before(&q).unwrap()[0].id;
    let b1 = record_id(&store, RecordKind::Document);
    assert_ne!(h1, h2);
    let c = at(16, 0, 0);
    assert!(store
        .put_document(&doc(h1, 1, d1_available, c, None))
        .unwrap());
    assert!(store
        .put_document(&doc(h2, 1, at(15, 0, 0), d2_computed, None))
        .unwrap());
    assert!(store
        .put_document(&doc(b1, 1, at(14, 30, 0), c, None))
        .unwrap());
    Fixture {
        _dir: dir,
        store,
        h1,
        h2,
    }
}

fn base() -> Fixture {
    fixture(at(14, 0, 0), at(16, 0, 0))
}

fn scope() -> DocumentScope<'static> {
    DocumentScope {
        kind: RecordKind::Headline,
        entity: None,
        available_from: None,
        cut: at(23, 0, 0),
        known_by: None,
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

fn doc_id(store: &Store, record_id: i64, version: u32) -> i64 {
    all_documents(store)
        .iter()
        .find(|d| d.record_id == record_id && d.sanitizer_version == version)
        .unwrap()
        .id
}

fn record_ids(rows: &[ScopedDocument]) -> Vec<i64> {
    rows.iter().map(|r| r.document.record_id).collect()
}

#[test]
fn cut_is_strict_to_the_nanosecond() {
    let f = base();
    let at_15 = DocumentScope {
        cut: at(15, 0, 0),
        ..scope()
    };
    assert_eq!(
        record_ids(&f.store.documents_of(&at_15).unwrap()),
        vec![f.h1]
    );
    let after = DocumentScope {
        cut: nano(at(15, 0, 0)),
        ..scope()
    };
    assert_eq!(
        record_ids(&f.store.documents_of(&after).unwrap()),
        vec![f.h1, f.h2]
    );
    let at_14 = DocumentScope {
        cut: at(14, 0, 0),
        ..scope()
    };
    assert!(f.store.documents_of(&at_14).unwrap().is_empty());
}

#[test]
fn available_from_is_inclusive_to_the_nanosecond() {
    let f = base();
    let from = |t, cut| DocumentScope {
        available_from: Some(t),
        cut,
        ..scope()
    };
    let rows = f
        .store
        .documents_of(&from(at(15, 0, 0), at(23, 0, 0)))
        .unwrap();
    assert_eq!(record_ids(&rows), vec![f.h2]);
    let rows = f
        .store
        .documents_of(&from(nano(at(15, 0, 0)), at(23, 0, 0)))
        .unwrap();
    assert!(rows.is_empty());
    let rows = f
        .store
        .documents_of(&from(at(14, 0, 0), at(23, 0, 0)))
        .unwrap();
    assert_eq!(record_ids(&rows), vec![f.h1, f.h2]);
    let rows = f
        .store
        .documents_of(&from(at(15, 0, 0), at(15, 0, 0)))
        .unwrap();
    assert!(rows.is_empty());
    let rows = f
        .store
        .documents_of(&from(at(16, 0, 0), at(15, 0, 0)))
        .unwrap();
    assert!(rows.is_empty());
}

#[test]
fn known_by_applies_to_computed_at_to_the_second() {
    let f = base();
    let known = |t| DocumentScope {
        known_by: Some(t),
        ..scope()
    };
    let rows = f.store.documents_of(&known(at(16, 0, 0))).unwrap();
    assert_eq!(record_ids(&rows), vec![f.h1, f.h2]);
    assert!(f
        .store
        .documents_of(&known(at(15, 59, 59)))
        .unwrap()
        .is_empty());

    let late = fixture(at(14, 0, 0), at(17, 0, 0));
    let rows = late.store.documents_of(&known(at(16, 0, 0))).unwrap();
    assert_eq!(record_ids(&rows), vec![late.h1]);
    let rows = late.store.documents_of(&scope()).unwrap();
    assert_eq!(record_ids(&rows), vec![late.h1, late.h2]);
}

#[test]
fn versions_and_duplicates_are_returned_ordered_by_available_at_then_id() {
    let f = base();
    let d1 = doc_id(&f.store, f.h1, 1);
    assert!(f
        .store
        .put_document(&doc(f.h1, 2, at(14, 0, 0), at(16, 0, 0), Some(d1)))
        .unwrap());
    assert!(f
        .store
        .put_document(&doc(f.h2, 2, at(13, 0, 0), at(16, 0, 0), None))
        .unwrap());
    let d2 = doc_id(&f.store, f.h2, 1);
    let d4 = doc_id(&f.store, f.h1, 2);
    let d5 = doc_id(&f.store, f.h2, 2);
    let rows = f.store.documents_of(&scope()).unwrap();
    let ids: Vec<i64> = rows.iter().map(|r| r.document.id).collect();
    assert_eq!(ids, vec![d5, d1, d4, d2]);
    assert_eq!(rows[2].document.duplicate_of, Some(d1));
}

#[test]
fn window_reads_the_available_at_of_the_document_not_of_the_record() {
    let f = fixture(at(13, 0, 0), at(16, 0, 0));
    let q = DocumentScope {
        cut: at(13, 30, 0),
        ..scope()
    };
    assert_eq!(record_ids(&f.store.documents_of(&q).unwrap()), vec![f.h1]);
}
