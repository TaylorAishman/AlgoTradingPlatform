//! R-735: `derive` marks an exact duplicate headline and a stale one.
//! Digest items: novelty, content_words (text), counting_session (calendar),
//! calendar (store), documents_of (store); S167-F13, S167-C033.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{DocumentQuery, DocumentRow, NewRecord, RecordKind};

fn config() -> Config {
    parse("[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n")
        .expect("config parses")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("date")
}

/// A headline of `entity` with the text `words`, available at `at`.
fn headline(entity: &str, words: &str, at: &str) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: format!("{entity}-{at}"),
        entity: entity.to_string(),
        published_at: None,
        received_at: instant(at),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([("text".to_string(), words.to_string())]),
    }
}

/// A store holding the sessions of 2024-02-23 to 2024-03-05 and `rows`.
fn store_with(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    let sessions = [
        "2024-02-23",
        "2024-02-26",
        "2024-02-27",
        "2024-02-28",
        "2024-02-29",
        "2024-03-01",
        "2024-03-04",
        "2024-03-05",
    ]
    .map(day);
    store.put_sessions(&sessions).expect("sessions");
    store.put_records(rows).expect("records");
    store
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
fn duplicate_and_stale_headlines_are_marked_by_the_five_session_prior() {
    let store = store_with(&[
        headline("AAPL", "alpha beta gamma", "2024-03-01T15:00:00Z"),
        headline("AAPL", "alpha beta gamma", "2024-03-04T15:00:00Z"),
        headline("AAPL", "alpha beta gamma delta", "2024-03-04T16:00:00Z"),
        headline("AAPL", "omega sigma", "2024-03-05T15:00:00Z"),
    ]);

    let report = derive(&store, &config(), instant("2024-03-06T00:00:00Z")).expect("derive");

    assert_eq!(report.duplicates, 1);
    let first = stored_at(&store, "2024-03-01T15:00:00Z");
    let same = stored_at(&store, "2024-03-04T15:00:00Z");
    let extended = stored_at(&store, "2024-03-04T16:00:00Z");
    let unrelated = stored_at(&store, "2024-03-05T15:00:00Z");
    assert_eq!(first.duplicate_of, None);
    assert_eq!(first.stale, Some(false));
    assert_eq!(same.duplicate_of, Some(first.id));
    assert_eq!(extended.duplicate_of, None);
    assert_eq!(extended.stale, Some(true)); // novelty 0.1339745962 < 0.75
    assert_eq!(unrelated.duplicate_of, None);
    assert_eq!(unrelated.stale, Some(false));
}

#[test]
fn same_text_of_another_entity_is_not_a_duplicate() {
    let store = store_with(&[
        headline("AAPL", "alpha beta gamma", "2024-03-01T15:00:00Z"),
        headline("MSFT", "alpha beta gamma", "2024-03-04T15:00:00Z"),
    ]);

    let report = derive(&store, &config(), instant("2024-03-06T00:00:00Z")).expect("derive");

    assert_eq!(report.duplicates, 0);
    assert_eq!(stored_at(&store, "2024-03-04T15:00:00Z").duplicate_of, None);
}

#[test]
fn similar_prior_six_sessions_back_does_not_make_a_headline_stale() {
    // 2024-02-23 is the sixth session before 2024-03-04.
    let store = store_with(&[
        headline("AAPL", "alpha beta gamma", "2024-02-23T15:00:00Z"),
        headline("AAPL", "alpha beta gamma delta", "2024-03-04T15:00:00Z"),
    ]);

    derive(&store, &config(), instant("2024-03-06T00:00:00Z")).expect("derive");

    assert_eq!(stored_at(&store, "2024-03-04T15:00:00Z").stale, Some(false));
}
