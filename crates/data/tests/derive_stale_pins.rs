//! R-993: `derive` applies the stale rule to a duplicate, names the first earlier equal document
//! as `duplicate_of`, counts a headline by the strict session cut, leaves the headline's own
//! session out of its prior, uses the stored sessions there are, and derives in `id` order.
//! Digest items: derive, parse, open_in_memory, put_records, NewRecord, put_sessions,
//! put_payload, NewPayload, documents_before, DocumentQuery; S167-F13.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{DocumentQuery, DocumentRow, NewPayload, NewRecord, RecordKind};

const X: &str = "alpha beta gamma";
const Y: &str = "alpha beta gamma delta";

const CALENDAR: [&str; 8] = [
    "2024-02-23",
    "2024-02-26",
    "2024-02-27",
    "2024-02-28",
    "2024-02-29",
    "2024-03-01",
    "2024-03-04",
    "2024-03-05",
];

fn config() -> Config {
    parse("[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n")
        .expect("config parses")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn now() -> DateTime<Utc> {
    instant("2024-03-06T00:00:00Z")
}

fn headline(text: &str, at: &str) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: format!("{text}-{at}"),
        entity: "AAPL".to_string(),
        published_at: None,
        received_at: instant(at),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([("text".to_string(), text.to_string())]),
    }
}

fn store_with_calendar(calendar: &[&str]) -> Store {
    let store = Store::open_in_memory().expect("store");
    let dates: Vec<NaiveDate> = calendar.iter().map(|d| d.parse().expect("date")).collect();
    store.put_sessions(&dates).expect("sessions");
    store
}

fn store_with(rows: &[NewRecord]) -> Store {
    let store = store_with_calendar(&CALENDAR);
    store.put_records(rows).expect("records");
    store
}

fn documents(store: &Store) -> Vec<DocumentRow> {
    let query = DocumentQuery {
        cut: Utc.with_ymd_and_hms(2030, 1, 1, 0, 0, 0).unwrap(),
        known_by: None,
    };
    let mut rows = store.documents_before(&query).expect("documents");
    rows.sort_by_key(|row| (row.available_at, row.id));
    rows
}

fn at(store: &Store, when: &str) -> DocumentRow {
    documents(store)
        .into_iter()
        .find(|d| d.available_at == instant(when))
        .expect("a document at that instant")
}

#[test]
fn duplicate_within_the_prior_is_stale_and_names_the_first() {
    let store = store_with(&[
        headline(X, "2024-03-01T15:00:00Z"),
        headline(X, "2024-03-04T15:00:00Z"),
    ]);

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!((report.documents, report.duplicates), (2, 1));
    let first = at(&store, "2024-03-01T15:00:00Z");
    let second = at(&store, "2024-03-04T15:00:00Z");
    assert_eq!(second.duplicate_of, Some(first.id));
    assert_eq!(second.stale, Some(true));
}

#[test]
fn duplicate_outside_the_prior_is_not_stale_but_still_a_duplicate() {
    let store = store_with(&[
        headline(X, "2024-02-23T15:00:00Z"),
        headline(X, "2024-03-04T15:00:00Z"),
    ]);

    derive(&store, &config(), now()).expect("derive");

    let first = at(&store, "2024-02-23T15:00:00Z");
    let second = at(&store, "2024-03-04T15:00:00Z");
    assert_eq!(second.duplicate_of, Some(first.id));
    assert_eq!(second.stale, Some(false));
}

#[test]
fn third_equal_headline_names_the_first_not_the_second() {
    let store = store_with(&[
        headline(X, "2024-03-01T15:00:00Z"),
        headline(X, "2024-03-04T15:00:00Z"),
        headline(X, "2024-03-05T15:00:00Z"),
    ]);

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!(report.duplicates, 2);
    let first = at(&store, "2024-03-01T15:00:00Z");
    let third = at(&store, "2024-03-05T15:00:00Z");
    assert_eq!(third.duplicate_of, Some(first.id));
}

#[test]
fn two_equal_headlines_of_one_instant_are_no_duplicates() {
    let mut other = headline(X, "2024-03-04T15:00:00Z");
    other.external_id = "second".to_string();
    let store = store_with(&[headline(X, "2024-03-04T15:00:00Z"), other]);

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!((report.documents, report.duplicates), (2, 0));
    let stored = documents(&store);
    assert_eq!(stored.len(), 2);
    assert_eq!(
        stored
            .iter()
            .map(|d| (d.duplicate_of, d.stale))
            .collect::<Vec<_>>(),
        vec![(None, Some(false)), (None, Some(false))]
    );
}

#[test]
fn headline_of_its_own_session_is_not_in_its_prior() {
    let store = store_with(&[
        headline(X, "2024-03-04T15:00:00Z"),
        headline(Y, "2024-03-04T16:00:00Z"),
    ]);

    derive(&store, &config(), now()).expect("derive");

    assert_eq!(at(&store, "2024-03-04T16:00:00Z").stale, Some(false));
}

#[test]
fn headline_before_the_close_counts_in_its_own_session_and_one_at_the_close_in_the_next() {
    let before = store_with(&[
        headline(X, "2024-03-01T20:59:59Z"),
        headline(Y, "2024-03-04T15:00:00Z"),
    ]);
    derive(&before, &config(), now()).expect("derive");
    assert_eq!(at(&before, "2024-03-04T15:00:00Z").stale, Some(true));

    let at_close = store_with(&[
        headline(X, "2024-03-01T21:00:00Z"),
        headline(Y, "2024-03-04T15:00:00Z"),
    ]);
    derive(&at_close, &config(), now()).expect("derive");
    assert_eq!(at(&at_close, "2024-03-04T15:00:00Z").stale, Some(false));
}

#[test]
fn prior_uses_the_stored_sessions_there_are() {
    let store = store_with_calendar(&["2024-02-29", "2024-03-01", "2024-03-04"]);
    store
        .put_records(&[
            headline(X, "2024-02-29T15:00:00Z"),
            headline(Y, "2024-03-04T15:00:00Z"),
        ])
        .expect("records");

    derive(&store, &config(), now()).expect("derive");

    assert_eq!(at(&store, "2024-02-29T15:00:00Z").stale, Some(false));
    assert_eq!(at(&store, "2024-03-04T15:00:00Z").stale, Some(true));
}

#[test]
fn mark_missed_in_id_order_stays_missed_and_a_second_derive_changes_nothing() {
    let store = store_with_calendar(&CALENDAR);
    store
        .put_records(&[headline(Y, "2024-03-04T15:00:00Z")])
        .expect("first call");
    store
        .put_records(&[headline(X, "2024-03-01T15:00:00Z")])
        .expect("second call");

    derive(&store, &config(), now()).expect("derive");

    assert_eq!(at(&store, "2024-03-04T15:00:00Z").stale, Some(false));
    let before = format!("{:?}", documents(&store));
    let again = derive(&store, &config(), now()).expect("derive");
    assert_eq!(again.documents, 0);
    assert_eq!(format!("{:?}", documents(&store)), before);
}

#[test]
fn equal_text_stored_in_reverse_instant_order_is_no_duplicate() {
    let store = store_with_calendar(&CALENDAR);
    store
        .put_records(&[headline(X, "2024-03-04T15:00:00Z")])
        .expect("first call");
    store
        .put_records(&[headline(X, "2024-03-01T15:00:00Z")])
        .expect("second call");

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!((report.documents, report.duplicates), (2, 0));
    assert_eq!(
        documents(&store)
            .iter()
            .map(|d| d.duplicate_of)
            .collect::<Vec<_>>(),
        vec![None, None]
    );
    let before = format!("{:?}", documents(&store));
    let again = derive(&store, &config(), now()).expect("derive");
    assert_eq!(again.documents, 0);
    assert_eq!(format!("{:?}", documents(&store)), before);
}

#[test]
fn document_record_has_no_duplicate_and_no_stale_mark() {
    let store = store_with_calendar(&CALENDAR);
    let sha = "d".repeat(64);
    store
        .put_payload(&NewPayload {
            sha256: &sha,
            source: "docs",
            request_key: &sha,
            received_at: instant("2024-03-04T15:00:00Z"),
            body: b"<p>alpha</p>",
        })
        .expect("payload");
    store
        .put_records(&[NewRecord {
            source: "docs".to_string(),
            kind: RecordKind::Document,
            external_id: "doc1".to_string(),
            entity: "AAPL".to_string(),
            published_at: None,
            received_at: instant("2024-03-04T15:00:00Z"),
            payload_sha256: sha.clone(),
            fields: BTreeMap::new(),
        }])
        .expect("records");

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!(report.documents, 1);
    let doc = at(&store, "2024-03-04T15:00:00Z");
    assert_eq!((doc.duplicate_of, doc.stale), (None, None));
}
