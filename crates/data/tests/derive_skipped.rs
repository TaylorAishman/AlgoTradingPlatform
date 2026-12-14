//! R-733: `derive` counts a record it cannot derive in `skipped` and continues.
//! Digest items: none; decision D-135.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::{derive, DeriveReport};
use pt_store::db::Store;
use pt_store::pit::{NewPayload, NewRecord, RecordKind};

fn config() -> Config {
    parse(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n",
    )
    .expect("config parses")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn sha(letter: &str) -> String {
    letter.repeat(64)
}

fn record(kind: RecordKind, external_id: &str, payload_sha256: String) -> NewRecord {
    NewRecord {
        source: "docs".to_string(),
        kind,
        external_id: external_id.to_string(),
        entity: "AAPL".to_string(),
        published_at: None,
        received_at: instant("2024-03-01T10:00:00Z"),
        payload_sha256,
        fields: BTreeMap::new(),
    }
}

fn store_payload(store: &Store, sha256: &str, body: &str) {
    store
        .put_payload(&NewPayload {
            sha256,
            source: "docs",
            request_key: sha256,
            received_at: instant("2024-03-01T10:00:00Z"),
            body: body.as_bytes(),
        })
        .expect("payload");
}

fn counts(report: &DeriveReport) -> (usize, usize, usize, usize) {
    (
        report.documents,
        report.duplicates,
        report.features,
        report.skipped,
    )
}

fn run(store: &Store) -> DeriveReport {
    derive(store, &config(), instant("2024-03-02T00:00:00Z")).expect("derive")
}

#[test]
fn a_document_without_a_stored_payload_is_skipped_and_derived_by_a_later_run() {
    let store = Store::open_in_memory().expect("store");
    store_payload(&store, &sha("a"), "first body");
    store_payload(&store, &sha("c"), "third body");
    store
        .put_records(&[
            record(RecordKind::Document, "d1", sha("a")),
            record(RecordKind::Document, "d2", sha("b")),
            record(RecordKind::Document, "d3", sha("c")),
        ])
        .expect("records");

    assert_eq!(counts(&run(&store)), (2, 0, 0, 1));

    store_payload(&store, &sha("b"), "second body");
    assert_eq!(counts(&run(&store)), (1, 0, 0, 0));
}

#[test]
fn a_headline_without_text_is_skipped_and_the_next_headline_is_derived() {
    let store = Store::open_in_memory().expect("store");
    let mut with_text = record(RecordKind::Headline, "h2", sha("a"));
    with_text
        .fields
        .insert("text".to_string(), "alpha beta".to_string());
    store
        .put_records(&[record(RecordKind::Headline, "h1", sha("a")), with_text])
        .expect("records");

    assert_eq!(counts(&run(&store)), (1, 0, 0, 1));
}

#[test]
fn a_gpa_record_without_a_decimal_value_is_skipped() {
    let store = Store::open_in_memory().expect("store");
    let mut fundamental = record(RecordKind::Fundamental, "f1", sha("a"));
    fundamental.fields = BTreeMap::from([
        ("fiscal_period".to_string(), "FY".to_string()),
        ("period_end".to_string(), "2023-09-30".to_string()),
        ("concept".to_string(), "revenue".to_string()),
        ("value".to_string(), "n/a".to_string()),
    ]);
    store.put_records(&[fundamental]).expect("records");

    assert_eq!(counts(&run(&store)), (0, 0, 0, 1));
}
