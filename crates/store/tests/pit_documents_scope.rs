//! R-940: `documents_of` returns the documents of the records of one kind, filtered by
//! entity, by the half-open window `[available_from, cut)` on the document's `available_at`
//! and by `known_by`, each with the entity, `external_id` and `fields_json` of its record,
//! ascending by `available_at` then `id`. Cards: none; decisions D-232, D-133, S65-X02.

use std::collections::BTreeMap;
use std::fmt::Debug;

use chrono::{DateTime, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{
    DocumentQuery, DocumentRow, DocumentScope, NewDocument, NewRecord, RecordKind, RecordQuery,
    ScopedDocument,
};
use tempfile::TempDir;

fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, h, m, s).unwrap()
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
    b1: i64,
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
        b1,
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

fn record_ids(rows: &[ScopedDocument]) -> Vec<i64> {
    rows.iter().map(|r| r.document.record_id).collect()
}

fn assert_traits<T: Debug + Clone + PartialEq + Eq>() {}

#[test]
fn scope_returns_documents_in_order_with_record_fields() {
    let f = base();
    let rows = f.store.documents_of(&scope()).unwrap();
    assert_eq!(record_ids(&rows), vec![f.h1, f.h2]);
    assert_eq!(rows[0].entity, "AAPL");
    assert_eq!(rows[1].entity, "MSFT");
    assert_eq!(rows[0].external_id, "h1");
    assert_eq!(rows[1].external_id, "h2");
    assert_eq!(rows[0].fields_json, r#"{"symbols":"AAPL"}"#);
    assert_eq!(rows[1].fields_json, "{}");
    let plain = all_documents(&f.store);
    for r in &rows {
        let same = plain.iter().find(|d| d.id == r.document.id).unwrap();
        assert_eq!(&r.document, same);
    }
}

#[test]
fn kind_selects_the_kind_of_the_record() {
    let f = base();
    let q = DocumentScope {
        kind: RecordKind::Document,
        ..scope()
    };
    let rows = f.store.documents_of(&q).unwrap();
    assert_eq!(record_ids(&rows), vec![f.b1]);
    assert_eq!(rows[0].entity, "AAPL");
    assert_eq!(rows[0].external_id, "f1");
    for kind in [RecordKind::Filing, RecordKind::Event] {
        let q = DocumentScope { kind, ..scope() };
        assert!(f.store.documents_of(&q).unwrap().is_empty());
    }
}

#[test]
fn entity_filter_is_exact_and_bound_as_a_parameter() {
    let f = base();
    let q = DocumentScope {
        entity: Some("AAPL"),
        ..scope()
    };
    assert_eq!(record_ids(&f.store.documents_of(&q).unwrap()), vec![f.h1]);
    for entity in ["aapl", "", "%", "AAPL' OR '1'='1"] {
        let q = DocumentScope {
            entity: Some(entity),
            ..scope()
        };
        assert!(f.store.documents_of(&q).unwrap().is_empty(), "{entity}");
    }
}

#[test]
fn empty_store_returns_no_row() {
    let (_d, store) = empty_store();
    assert!(store.documents_of(&scope()).unwrap().is_empty());
}

#[test]
fn scope_and_scoped_document_derive_the_comparison_traits() {
    assert_traits::<DocumentScope<'static>>();
    assert_traits::<ScopedDocument>();
}
