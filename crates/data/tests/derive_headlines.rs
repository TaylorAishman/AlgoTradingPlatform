//! R-727: `derive` stores one cleaned document per headline record.
//! Digest items: clean, SANITIZER_VERSION (text), records_without_document, put_document (store).

use std::collections::BTreeMap;

use chrono::{DateTime, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{DocumentQuery, DocumentRow, NewRecord, RecordKind};

const ALPHA_BETA_GAMMA_SHA256: &str =
    "a53fb55d1133524d9f58398c09e03737736a84d98059537401af8e5e7520791b";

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

fn headline(external_id: &str, field_pairs: &[(&str, &str)]) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: external_id.to_string(),
        entity: "AAPL".to_string(),
        published_at: None,
        received_at: instant("2024-03-01T10:00:00Z"),
        payload_sha256: "p".repeat(64),
        fields: field_pairs
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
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
    store.documents_before(&query).expect("documents")
}

#[test]
fn headline_gets_one_cleaned_document_and_a_second_derive_adds_none() {
    let store = store_with(&[headline("h1", &[("text", "  Alpha\tbeta \u{0} gamma  ")])]);
    let now = instant("2024-03-02T00:00:00Z");

    let first = derive(&store, &config(), now).expect("derive");
    assert_eq!(
        (
            first.documents,
            first.duplicates,
            first.features,
            first.skipped
        ),
        (1, 0, 0, 0)
    );
    let stored = documents(&store);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].text, "Alpha beta gamma");
    assert_eq!(stored[0].text_sha256, ALPHA_BETA_GAMMA_SHA256);
    assert_eq!(stored[0].sanitizer_version, 1);
    assert!(!stored[0].truncated);
    assert_eq!(stored[0].available_at, instant("2024-03-01T10:00:00Z"));
    assert_eq!(stored[0].computed_at, now);

    let second = derive(&store, &config(), instant("2024-03-03T00:00:00Z")).expect("derive");
    assert_eq!(second.documents, 0);
    assert_eq!(documents(&store).len(), 1);
}

#[test]
fn headline_without_text_field_is_skipped() {
    let store = store_with(&[headline("h2", &[("title", "no text field")])]);

    let report = derive(&store, &config(), instant("2024-03-02T00:00:00Z")).expect("derive");

    assert_eq!(
        (
            report.documents,
            report.duplicates,
            report.features,
            report.skipped
        ),
        (0, 0, 0, 1)
    );
    assert!(documents(&store).is_empty());
}

#[test]
fn text_over_ten_times_max_text_chars_is_stored_cut_and_truncated() {
    // max_text_chars is 50, so the cap is 500 characters.
    let store = store_with(&[headline("h3", &[("text", &"x".repeat(501))])]);

    derive(&store, &config(), instant("2024-03-02T00:00:00Z")).expect("derive");

    let stored = documents(&store);
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].text, "x".repeat(500));
    assert!(stored[0].truncated);
}
