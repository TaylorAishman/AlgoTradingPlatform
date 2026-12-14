//! R-977: the headline window and the `sestm` score of `load_inputs` (D-289, D-286, D-237,
//! S65-X02, S167-X04; Arch 6.9 "`load_inputs`, exact"). Every call is for session 2024-03-01 with
//! `created_at` 2024-03-01T22:30:00Z; each case has its own store.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::HeadlineRow;
use pt_agent::store_view::load_inputs;
use pt_config::config::parse;
use pt_store::db::Store;
use pt_store::pit::{NewDocument, NewFeature, NewRecord, RecordKind, RecordQuery};

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";
const COMPUTED: &str = "2024-03-01T16:00:00Z";
/// The tolerance of R-977 for a stored value.
const TOL: f64 = 1e-9;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

/// A store holding the sessions of the dates `sessions`.
fn store_with(sessions: &[&str]) -> Store {
    let store = Store::open_in_memory().expect("a store");
    let dates: Vec<NaiveDate> = sessions.iter().map(|d| day(d)).collect();
    store.put_sessions(&dates).expect("sessions stored");
    store
}

/// A headline of `entity`, available `available`: its external ID is `entity` and the instant.
fn headline(entity: &str, available: &str) -> (NewRecord, DateTime<Utc>) {
    let record = NewRecord {
        source: "wire".into(),
        kind: RecordKind::Headline,
        external_id: format!("{entity}-{available}"),
        entity: entity.into(),
        published_at: None,
        received_at: at(available),
        payload_sha256: format!("p-{entity}-{available}"),
        fields: BTreeMap::new(),
    };
    (record, at(available))
}

/// Stores the headlines, each with one document of version 1 available at its instant.
fn put_headlines(store: &Store, headlines: &[(NewRecord, DateTime<Utc>)]) {
    let records: Vec<NewRecord> = headlines.iter().map(|(r, _)| r.clone()).collect();
    store.put_records(&records).expect("records stored");
    let query = RecordQuery {
        kind: RecordKind::Headline,
        entity: None,
        cut: at("2030-01-01T00:00:00Z"),
        available_from: None,
        limit: u32::MAX,
    };
    let ids: BTreeMap<String, i64> = store
        .records_before(&query)
        .expect("records read")
        .into_iter()
        .map(|r| (r.external_id, r.id))
        .collect();
    headlines.iter().for_each(|(record, available)| {
        let document = NewDocument {
            record_id: ids[&record.external_id],
            sanitizer_version: 1,
            text: "text",
            text_sha256: "t",
            truncated: false,
            duplicate_of: None,
            stale: None,
            available_at: *available,
            computed_at: at(COMPUTED),
        };
        assert!(store.put_document(&document).expect("document stored"));
    });
}

/// A `sestm_score` row of `entity` of version 1.
fn score<'a>(
    entity: &'a str,
    value: f64,
    period: &'a str,
    times: (&str, &str),
    sha: &'a str,
) -> NewFeature<'a> {
    NewFeature {
        entity,
        name: "sestm_score",
        version: 1,
        period,
        value,
        available_at: at(times.0),
        computed_at: at(times.1),
        inputs_sha256: sha,
    }
}

fn load(store: &Store) -> Vec<HeadlineRow> {
    let mut rows = load_inputs(
        store,
        &parse(CONFIG).expect("the config parses"),
        "agent-0123456789abcdef",
        &BTreeSet::new(),
        day("2024-03-01"),
        at("2024-03-01T22:30:00Z"),
    )
    .expect("load_inputs succeeds")
    .headlines;
    rows.sort_by_key(|r| (r.available_at, r.id));
    rows
}

fn instants(rows: &[HeadlineRow]) -> Vec<DateTime<Utc>> {
    rows.iter().map(|r| r.available_at).collect()
}

/// The `sestm` of the only row, which is within `TOL` of `expected`.
fn assert_only_sestm(rows: &[HeadlineRow], expected: f64) {
    assert_eq!(rows.len(), 1);
    let got = rows[0].sestm.expect("a sestm value");
    assert!(
        (got - expected).abs() < TOL,
        "sestm {got}, expected {expected}"
    );
}

#[test]
fn the_window_starts_at_the_previous_session_cut_inclusive() {
    // R-977 (1), D-289: 02-29T20:59:59Z is out, 02-29T21:00:00Z is in.
    let store = store_with(&["2024-02-29", "2024-03-01"]);
    put_headlines(
        &store,
        &[
            headline("AAPL", "2024-02-29T20:59:59Z"),
            headline("AAPL", "2024-02-29T21:00:00Z"),
        ],
    );
    assert_eq!(instants(&load(&store)), vec![at("2024-02-29T21:00:00Z")]);
}

#[test]
fn a_session_with_no_session_before_it_has_a_window_without_a_start() {
    // R-977 (2), D-286: the one stored session is 2024-03-01.
    let store = store_with(&["2024-03-01"]);
    put_headlines(&store, &[headline("AAPL", "2024-02-20T12:00:00Z")]);
    assert_eq!(instants(&load(&store)), vec![at("2024-02-20T12:00:00Z")]);
}

#[test]
fn a_store_without_a_session_has_a_window_without_a_start() {
    // R-977 (3), D-286.
    let store = store_with(&[]);
    put_headlines(&store, &[headline("AAPL", "2024-02-20T12:00:00Z")]);
    assert_eq!(instants(&load(&store)), vec![at("2024-02-20T12:00:00Z")]);
}

#[test]
fn a_session_not_stored_takes_the_latest_stored_session_before_it_as_the_start() {
    // R-977 (4), D-286: only 2024-02-29 is stored, so the window starts 02-29T21:00:00Z.
    let store = store_with(&["2024-02-29"]);
    put_headlines(
        &store,
        &[
            headline("AAPL", "2024-02-20T12:00:00Z"),
            headline("AAPL", "2024-03-01T10:00:00Z"),
        ],
    );
    assert_eq!(instants(&load(&store)), vec![at("2024-03-01T10:00:00Z")]);
}

/// The five features of R-977 (5) but for the 0.5 one when `with_half` is false.
fn sestm_features(with_half: bool) -> Vec<NewFeature<'static>> {
    let rows = vec![
        score(
            "AAPL",
            0.25,
            "2024-03-01",
            ("2024-03-01T20:00:00Z", "2024-03-01T21:30:00Z"),
            "a",
        ),
        score(
            "AAPL",
            0.5,
            "2024-03-01",
            ("2024-03-01T20:30:00Z", "2024-03-01T22:30:00Z"),
            "b",
        ),
        score(
            "AAPL",
            0.75,
            "2024-03-01",
            ("2024-03-01T21:00:00Z", "2024-03-01T21:30:00Z"),
            "c",
        ),
        score(
            "AAPL",
            0.875,
            "2024-02-29",
            ("2024-03-01T20:45:00Z", "2024-03-01T21:30:00Z"),
            "d",
        ),
        score(
            "AAPL",
            0.9,
            "2024-03-01",
            ("2024-03-01T20:50:00Z", "2024-03-01T22:30:01Z"),
            "e",
        ),
    ];
    rows.into_iter()
        .filter(|f| with_half || f.inputs_sha256 != "b")
        .collect()
}

fn sestm_store(with_half: bool) -> Store {
    let store = store_with(&[]);
    put_headlines(&store, &[headline("AAPL", "2024-03-01T15:00:00Z")]);
    store
        .put_features(&sestm_features(with_half))
        .expect("features stored");
    store
}

#[test]
fn sestm_is_the_last_row_by_available_at_known_at_created_at_before_the_cut() {
    // R-977 (5), D-289: the 0.75 row is available at the cut, the 0.875 row is of another period,
    // the 0.9 row is computed one second after `created_at`; the 0.5 row, computed at
    // `created_at`, is the last of the rest by `available_at`.
    assert_only_sestm(&load(&sestm_store(true)), 0.5);
}

#[test]
fn sestm_without_the_last_row_is_the_row_before_it() {
    // R-977 (5): the same store without the 0.5 row gives 0.25.
    assert_only_sestm(&load(&sestm_store(false)), 0.25);
}

#[test]
fn sestm_is_read_for_the_cleaned_entity_and_none_for_an_entity_without_a_stock() {
    // R-977 (6), Q-R29: `MS`, U+0007, `FT` is listed as `MSFT` and `wire` as `wire`; the MSFT
    // feature is of the stored entity, which is not the cleaned one, so both rows hold `None`.
    let store = store_with(&[]);
    put_headlines(
        &store,
        &[
            headline("MS\u{7}FT", "2024-03-01T15:00:00Z"),
            headline("wire", "2024-03-01T15:00:00Z"),
        ],
    );
    store
        .put_features(&[score(
            "MSFT",
            0.5,
            "2024-03-01",
            ("2024-03-01T20:00:00Z", "2024-03-01T21:30:00Z"),
            "m",
        )])
        .expect("features stored");
    let mut rows: Vec<(String, Option<f64>)> = load(&store)
        .into_iter()
        .map(|r| (r.symbol, r.sestm))
        .collect();
    rows.sort_by(|a, b| a.0.cmp(&b.0));
    assert_eq!(
        rows,
        vec![("MSFT".to_string(), None), ("wire".to_string(), None)]
    );
}
