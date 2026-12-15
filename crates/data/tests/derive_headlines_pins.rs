//! R-992: `derive` hashes the stored text of a headline document, stores an empty cleaned
//! headline, counts a headline without `text` in `skipped` at every run, and derives a
//! headline whatever `now` is.
//! Digest items: derive, parse, open_in_memory, put_records, NewRecord, DeriveReport,
//! documents_before, DocumentQuery.

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{DocumentQuery, DocumentRow, NewRecord, RecordKind};

const X500_SHA256: &str = "c38c2bf3055c516a98ac5d97f30e7c364e827bc0199e1c3415b794afbe55dcad";
const EMPTY_SHA256: &str = "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855";

fn config() -> Config {
    parse(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\nmax_text_chars = 50\n",
    )
    .expect("config parses")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn record(external_id: &str, entity: &str, at: &str, fields: &[(&str, &str)]) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: external_id.to_string(),
        entity: entity.to_string(),
        published_at: None,
        received_at: instant(at),
        payload_sha256: "p".repeat(64),
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

fn headline(external_id: &str, entity: &str, text: &str, at: &str) -> NewRecord {
    record(external_id, entity, at, &[("text", text)])
}

fn store_with(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    store.put_records(rows).expect("records");
    store
}

fn documents(store: &Store) -> Vec<DocumentRow> {
    let query = DocumentQuery {
        cut: Utc.with_ymd_and_hms(2030, 1, 1, 0, 0, 0).unwrap(),
        known_by: None,
    };
    let mut rows = store.documents_before(&query).expect("documents");
    rows.sort_by_key(|row| row.available_at);
    rows
}

fn now() -> DateTime<Utc> {
    instant("2024-03-02T00:00:00Z")
}

#[test]
fn stored_text_of_a_capped_headline_is_hashed() {
    let store = store_with(&[headline(
        "h1",
        "AAPL",
        &"x".repeat(501),
        "2024-03-01T10:00:00Z",
    )]);

    derive(&store, &config(), now()).expect("derive");

    let stored = documents(&store);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].text, "x".repeat(500));
    assert_eq!(stored[0].text_sha256, X500_SHA256);
}

#[test]
fn empty_cleaned_headline_is_a_document_and_a_second_empty_is_its_duplicate() {
    let store = store_with(&[
        headline("h1", "AAPL", "   ", "2024-03-01T10:00:00Z"),
        headline("h2", "AAPL", "", "2024-03-01T11:00:00Z"),
    ]);

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!(
        (report.documents, report.duplicates, report.skipped),
        (2, 1, 0)
    );
    let stored = documents(&store);
    assert_eq!(stored.len(), 2);
    assert_eq!(stored[0].text, "");
    assert!(!stored[0].truncated);
    assert_eq!(stored[0].text_sha256, EMPTY_SHA256);
    assert_eq!(stored[0].duplicate_of, None);
    assert_eq!(stored[1].duplicate_of, Some(stored[0].id));
}

#[test]
fn headline_without_text_is_skipped_at_every_run() {
    let store = store_with(&[record(
        "h1",
        "AAPL",
        "2024-03-01T10:00:00Z",
        &[("title", "no text")],
    )]);

    let first = derive(&store, &config(), now()).expect("derive");
    let second = derive(&store, &config(), now()).expect("derive");

    assert_eq!((first.documents, first.skipped), (0, 1));
    assert_eq!((second.documents, second.skipped), (0, 1));
    assert!(documents(&store).is_empty());
}

#[test]
fn headline_is_derived_when_now_precedes_its_available_at() {
    let store = store_with(&[headline("h1", "AAPL", "alpha", "2024-03-01T10:00:00Z")]);

    let report = derive(&store, &config(), instant("2024-02-01T00:00:00Z")).expect("derive");

    assert_eq!(report.documents, 1);
    let stored = documents(&store);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].available_at, instant("2024-03-01T10:00:00Z"));
    assert_eq!(stored[0].computed_at, instant("2024-02-01T00:00:00Z"));
}

#[test]
fn derive_report_clones_equal_and_debug_names_documents() {
    let store = store_with(&[headline("h1", "AAPL", "alpha", "2024-03-01T10:00:00Z")]);

    let report = derive(&store, &config(), instant("2024-02-01T00:00:00Z")).expect("derive");

    assert_eq!(report.clone(), report);
    assert!(format!("{report:?}").contains("documents: 1"));
}
