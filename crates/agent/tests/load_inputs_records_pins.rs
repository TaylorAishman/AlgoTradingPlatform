//! R-976: the windows, the text and the versions of the `events` and `filings` of `load_inputs`
//! (D-289, D-288, S65-X02, S1-R65; Arch 6.9 "`load_inputs`, exact"). Every call is for session
//! 2024-03-01 (cut 2024-03-01T21:00:00Z) with `created_at` 2024-03-01T22:30:00Z.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs};
use pt_agent::store_view::load_inputs;
use pt_config::config::{parse, Config};
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";
const JAN: &str = "2024-01-10T12:00:00Z";

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_sessions(&[day("2024-02-28"), day("2024-02-29"), day("2024-03-01")])
        .expect("sessions stored");
    store
}

fn config() -> Config {
    parse(CONFIG).expect("the config parses")
}

/// A record of source `edgar`, never published, received at `received`.
fn record(
    kind: RecordKind,
    ids: (&str, &str),
    received: &str,
    fields: &[(&str, &str)],
) -> NewRecord {
    NewRecord {
        source: "edgar".into(),
        kind,
        external_id: ids.1.into(),
        entity: ids.0.into(),
        published_at: None,
        received_at: at(received),
        payload_sha256: format!("p-{received}-{}", fields.len()),
        fields: fields
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect::<BTreeMap<_, _>>(),
    }
}

/// An event record of external ID `name`, named `name`, scheduled at the text `scheduled`.
fn event(name: &str, received: &str, scheduled: &str) -> NewRecord {
    record(
        RecordKind::Event,
        ("FOMC", name),
        received,
        &[("name", name), ("scheduled_at", scheduled)],
    )
}

/// An AAPL filing record received at `received`, its external ID the received text.
fn filing(received: &str) -> NewRecord {
    record(
        RecordKind::Filing,
        ("AAPL", received),
        received,
        &[("form", "10-K")],
    )
}

fn load(rows: &[NewRecord]) -> BundleInputs {
    let store = store();
    store.put_records(rows).expect("records stored");
    load_inputs(
        &store,
        &config(),
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        day("2024-03-01"),
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds")
}

fn event_names(inputs: &BundleInputs) -> Vec<String> {
    let mut names: Vec<String> = inputs.events.iter().map(|e| e.name.clone()).collect();
    names.sort();
    names
}

#[test]
fn events_are_listed_after_the_cut_up_to_336_hours_after_it() {
    // R-976 (1), D-289: 21:00:00Z is the cut, not listed; one second later is; 14 days later
    // exactly is; one second more is not.
    let rows = [
        event("a", JAN, "2024-03-01T21:00:00Z"),
        event("b", JAN, "2024-03-01T21:00:01Z"),
        event("c", JAN, "2024-03-15T21:00:00Z"),
        event("d", JAN, "2024-03-15T21:00:01Z"),
    ];
    assert_eq!(event_names(&load(&rows)), vec!["b", "c"]);
}

#[test]
fn an_event_name_is_cleaned_and_cut_to_400_characters() {
    // R-976 (2), D-288: spaces trimmed and the control character dropped; 5,000 characters are
    // cut to 400.
    let long = "x".repeat(5000);
    let rows = [
        event(" F\u{7}OMC ", JAN, "2024-03-05T00:00:00Z"),
        record(
            RecordKind::Event,
            ("FOMC", "long"),
            JAN,
            &[("name", &long), ("scheduled_at", "2024-03-05T00:00:00Z")],
        ),
    ];
    assert_eq!(
        event_names(&load(&rows)),
        vec!["FOMC".to_string(), "x".repeat(400)]
    );
}

#[test]
fn an_event_whose_scheduled_at_holds_a_control_character_has_no_row() {
    // R-976 (2): `2024-03-05T00:00`, U+0007, `:00Z` is not an RFC 3339 instant.
    let rows = [event("bad", JAN, "2024-03-05T00:00\u{7}:00Z")];
    assert!(load(&rows).events.is_empty());
}

#[test]
fn a_restated_event_is_listed_once_per_stored_version() {
    // R-976 (3), Q-R31: two versions of the external ID `jobs` give two rows, one per instant,
    // and the bundle text holds two entries.
    let rows = [
        record(
            RecordKind::Event,
            ("FOMC", "jobs"),
            JAN,
            &[("name", "Jobs"), ("scheduled_at", "2024-03-08T13:30:00Z")],
        ),
        record(
            RecordKind::Event,
            ("FOMC", "jobs"),
            "2024-01-11T12:00:00Z",
            &[("name", "Jobs"), ("scheduled_at", "2024-03-08T14:00:00Z")],
        ),
    ];
    let inputs = load(&rows);
    let mut listed: Vec<_> = inputs
        .events
        .iter()
        .map(|e| (e.name.clone(), e.scheduled_at))
        .collect();
    listed.sort();
    assert_eq!(
        listed,
        vec![
            ("Jobs".to_string(), at("2024-03-08T13:30:00Z")),
            ("Jobs".to_string(), at("2024-03-08T14:00:00Z")),
        ]
    );
    let text = build(&inputs, 1_000_000);
    let value: serde_json::Value = serde_json::from_str(&text).expect("the bundle is JSON");
    assert_eq!(value["events"].as_array().map(Vec::len), Some(2));
}

#[test]
fn filings_are_listed_from_720_hours_before_the_cut_to_the_cut_excluded() {
    // R-976 (4), D-289: 720 h before the cut is 2024-01-31T21:00:00Z, listed, one second earlier
    // is not; one second before the cut is listed; the cut itself is not.
    let rows = [
        filing("2024-01-31T20:59:59Z"),
        filing("2024-01-31T21:00:00Z"),
        filing("2024-03-01T20:59:59Z"),
        filing("2024-03-01T21:00:00Z"),
    ];
    let mut listed: Vec<_> = load(&rows).filings.iter().map(|f| f.available_at).collect();
    listed.sort();
    assert_eq!(
        listed,
        vec![at("2024-01-31T21:00:00Z"), at("2024-03-01T20:59:59Z")]
    );
}
