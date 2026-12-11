//! R-912: `put_records` accepts a white-space-only `external_id`, an empty `source` and an
//! empty `entity`; an empty `external_id` is refused; the record types keep their derives.
//! Cards: D-199.

use std::collections::BTreeMap;

use chrono::{TimeZone, Utc};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{
    FetchLog, NewPayload, NewRecord, PutStats, RecordKind, RecordQuery, RecordRow,
};

fn record(id: &str, source: &str, entity: &str) -> NewRecord {
    NewRecord {
        source: source.into(),
        kind: RecordKind::Headline,
        external_id: id.into(),
        entity: entity.into(),
        published_at: None,
        received_at: Utc.with_ymd_and_hms(2024, 3, 1, 15, 30, 0).unwrap(),
        payload_sha256: "p".into(),
        fields: BTreeMap::new(),
    }
}

fn derives_debug_clone_eq<T: std::fmt::Debug + Clone + PartialEq + Eq>() {}
fn derives_debug_clone_copy_eq<T: std::fmt::Debug + Clone + Copy + PartialEq + Eq>() {}

#[test]
fn white_space_ids_empty_source_and_empty_entity_are_accepted_and_read_back() {
    // R-912, D-199: one batch of four, each otherwise valid.
    let store = Store::open_in_memory().unwrap();
    let rows = [
        record(" ", "s", "AAPL"),
        record("\t\n", "s", "AAPL"),
        record("x1", "", "AAPL"),
        record("x2", "s", ""),
    ];
    let stats = store.put_records(&rows).unwrap();
    assert_eq!(
        stats,
        PutStats {
            inserted: 4,
            duplicates: 0
        }
    );
    let q = RecordQuery {
        kind: RecordKind::Headline,
        entity: None,
        cut: Utc.with_ymd_and_hms(2024, 3, 2, 0, 0, 0).unwrap(),
        available_from: None,
        limit: 100,
    };
    let got = store.records_before(&q).unwrap();
    let triples: Vec<(&str, &str, &str)> = got
        .iter()
        .map(|r| (r.external_id.as_str(), r.source.as_str(), r.entity.as_str()))
        .collect();
    assert_eq!(
        triples,
        vec![
            (" ", "s", "AAPL"),
            ("\t\n", "s", "AAPL"),
            ("x1", "", "AAPL"),
            ("x2", "s", ""),
        ]
    );
}

#[test]
fn a_batch_whose_only_row_has_an_empty_external_id_is_invalid() {
    // R-912: the message is not compared.
    let store = Store::open_in_memory().unwrap();
    let err = store.put_records(&[record("", "s", "AAPL")]).unwrap_err();
    assert!(matches!(err, StoreError::Invalid(_)), "got {err:?}");
}

#[test]
fn record_types_keep_their_derives() {
    // R-912: compile-time check.
    derives_debug_clone_eq::<NewPayload<'static>>();
    derives_debug_clone_eq::<FetchLog<'static>>();
    derives_debug_clone_eq::<NewRecord>();
    derives_debug_clone_eq::<RecordRow>();
    derives_debug_clone_eq::<RecordQuery<'static>>();
    derives_debug_clone_copy_eq::<PutStats>();
    derives_debug_clone_copy_eq::<RecordKind>();
}
