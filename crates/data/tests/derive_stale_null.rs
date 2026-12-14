//! R-996: `derive` stores `stale` NULL for a headline with no counting session.
//! Digest items: counting_session (calendar), put_sessions, documents_before (store); D-308.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::{derive, DeriveReport};
use pt_store::db::Store;
use pt_store::pit::{DocumentQuery, DocumentRow, NewRecord, RecordKind};

const X: &str = "alpha beta gamma";
const Y: &str = "alpha beta gamma delta";

fn config() -> Config {
    parse("[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n")
        .expect("config parses")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn headline(entity: &str, text: &str, at: &str) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: format!("{entity}-{at}"),
        entity: entity.to_string(),
        published_at: None,
        received_at: instant(at),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([("text".to_string(), text.to_string())]),
    }
}

/// Puts the sessions of 2024-02-23 to 2024-03-05 into `store`.
fn put_calendar(store: &Store) {
    let sessions: Vec<NaiveDate> = [
        "2024-02-23",
        "2024-02-26",
        "2024-02-27",
        "2024-02-28",
        "2024-02-29",
        "2024-03-01",
        "2024-03-04",
        "2024-03-05",
    ]
    .iter()
    .map(|d| d.parse().expect("date"))
    .collect();
    store.put_sessions(&sessions).expect("sessions");
}

/// A store holding `rows` and the calendar.
fn store_with_calendar(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    put_calendar(&store);
    store.put_records(rows).expect("records");
    store
}

/// A store holding `rows` and no calendar.
fn store_without_calendar(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    store.put_records(rows).expect("records");
    store
}

fn run(store: &Store) -> DeriveReport {
    derive(store, &config(), instant("2024-03-07T00:00:00Z")).expect("derive")
}

fn stored_at(store: &Store, at: &str) -> DocumentRow {
    let query = DocumentQuery {
        cut: Utc.with_ymd_and_hms(2030, 1, 1, 0, 0, 0).unwrap(),
        known_by: None,
    };
    let rows = store.documents_before(&query).expect("documents");
    rows.into_iter()
        .find(|d| d.available_at == instant(at))
        .expect("a document at that instant")
}

#[test]
fn headline_in_a_store_without_calendar_has_null_stale() {
    let store = store_without_calendar(&[headline("AAPL", X, "2024-03-01T15:00:00Z")]);

    let report = run(&store);

    assert_eq!(
        (report.documents, report.duplicates, report.skipped),
        (1, 0, 0)
    );
    let doc = stored_at(&store, "2024-03-01T15:00:00Z");
    assert_eq!(doc.stale, None);
    assert_eq!(doc.duplicate_of, None);
}

#[test]
fn headline_at_the_cut_of_the_last_session_has_null_stale_and_one_second_before_has_zero() {
    let at_cut = store_with_calendar(&[headline("AAPL", X, "2024-03-05T21:00:00Z")]);
    let before_cut = store_with_calendar(&[headline("AAPL", X, "2024-03-05T20:59:59Z")]);

    run(&at_cut);
    run(&before_cut);

    assert_eq!(stored_at(&at_cut, "2024-03-05T21:00:00Z").stale, None);
    assert_eq!(
        stored_at(&before_cut, "2024-03-05T20:59:59Z").stale,
        Some(false)
    );
}

#[test]
fn duplicate_without_calendar_keeps_its_mark_and_has_null_stale() {
    let store = store_without_calendar(&[
        headline("AAPL", X, "2024-03-01T15:00:00Z"),
        headline("AAPL", X, "2024-03-04T15:00:00Z"),
    ]);

    let report = run(&store);

    assert_eq!(report.duplicates, 1);
    let first = stored_at(&store, "2024-03-01T15:00:00Z");
    let second = stored_at(&store, "2024-03-04T15:00:00Z");
    assert_eq!(second.duplicate_of, Some(first.id));
    assert_eq!(first.stale, None);
    assert_eq!(second.stale, None);
}

#[test]
fn headline_after_the_calendar_has_null_stale_and_its_covered_prior_has_zero() {
    let store = store_with_calendar(&[
        headline("AAPL", X, "2024-03-05T15:00:00Z"),
        headline("AAPL", Y, "2024-03-06T15:00:00Z"),
    ]);

    run(&store);

    assert_eq!(stored_at(&store, "2024-03-06T15:00:00Z").stale, None);
    assert_eq!(stored_at(&store, "2024-03-05T15:00:00Z").stale, Some(false));
}

#[test]
fn second_derive_after_the_calendar_is_stored_leaves_stale_null() {
    let store = store_without_calendar(&[headline("AAPL", X, "2024-03-01T15:00:00Z")]);
    run(&store);
    put_calendar(&store);

    let again = run(&store);

    assert_eq!(again.documents, 0);
    assert_eq!(stored_at(&store, "2024-03-01T15:00:00Z").stale, None);
}

#[test]
fn covered_headline_with_a_similar_prior_is_still_stale() {
    let store = store_with_calendar(&[
        headline("AAPL", X, "2024-03-01T15:00:00Z"),
        headline("AAPL", Y, "2024-03-04T15:00:00Z"),
    ]);

    run(&store);

    assert_eq!(stored_at(&store, "2024-03-04T15:00:00Z").stale, Some(true));
}
