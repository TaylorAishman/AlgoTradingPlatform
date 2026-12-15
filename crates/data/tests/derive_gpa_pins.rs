//! R-994: `derive` computes `gpa` from the latest valid value of each concept available before
//! `now`, counts in `skipped` only an annual record of the three concepts without a decimal
//! value or without a `period_end`, hashes the three normalised inputs, and stores the rows of
//! a stock in `period_end` order.
//! Digest items: derive, parse, open_in_memory, put_records, NewRecord, features_known,
//! FeatureRow; D-313.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{FeatureRow, NewRecord, RecordKind};

/// The largest difference allowed between a stored f64 `gpa` and its expected value (R-994).
const TOL: f64 = 1e-9;

/// The lower-case hex SHA-256 of `assets=200\ncost_of_revenue=60\nrevenue=100` (R-994 case 1).
const BASE_SHA: &str = "33544e4aac2cea97dba8ce6ff695cbdc56c8cde5604f7e64aaec6742e25acc27";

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

fn now() -> DateTime<Utc> {
    instant("2023-11-04T00:00:00Z")
}

/// A record with every field present, for the period ending `period_end`.
fn record_for(
    period_end: &str,
    fiscal_period: &str,
    concept: &str,
    number: &str,
    available: &str,
) -> NewRecord {
    NewRecord {
        source: "xbrl".to_string(),
        kind: RecordKind::Fundamental,
        external_id: format!("{period_end}-{fiscal_period}-{concept}-{number}-{available}"),
        entity: "AAPL".to_string(),
        published_at: None,
        received_at: instant(available),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([
            ("fiscal_period".to_string(), fiscal_period.to_string()),
            ("period_end".to_string(), period_end.to_string()),
            ("concept".to_string(), concept.to_string()),
            ("value".to_string(), number.to_string()),
        ]),
    }
}

fn record(fiscal_period: &str, concept: &str, number: &str, available: &str) -> NewRecord {
    record_for("2023-09-30", fiscal_period, concept, number, available)
}

/// The base of R-994: revenue 100, cost 60, assets 200.
fn base() -> Vec<NewRecord> {
    vec![
        record("FY", "revenue", "100", "2023-11-03T10:00:00Z"),
        record("FY", "cost_of_revenue", "60", "2023-11-03T10:00:00Z"),
        record("FY", "assets", "200", "2023-11-03T10:05:00Z"),
    ]
}

fn base_with_revenue(number: &str) -> Vec<NewRecord> {
    let mut rows = base();
    rows[0] = record("FY", "revenue", number, "2023-11-03T10:00:00Z");
    rows
}

fn store_with(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    store.put_records(rows).expect("records");
    store
}

fn gpa_rows(store: &Store) -> Vec<FeatureRow> {
    store.features_known("AAPL", "gpa", None).expect("features")
}

fn assert_close(actual: f64, expected: f64) {
    assert!((actual - expected).abs() < TOL, "{actual} != {expected}");
}

#[test]
fn the_row_hashes_the_three_sorted_normalised_inputs() {
    let store = store_with(&base());

    derive(&store, &config(), now()).expect("derive");

    let rows = gpa_rows(&store);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].inputs_sha256, BASE_SHA);
}

#[test]
fn values_written_with_trailing_zeros_give_the_same_hash() {
    let store = store_with(&[
        record("FY", "revenue", "100.0", "2023-11-03T10:00:00Z"),
        record("FY", "cost_of_revenue", "60.00", "2023-11-03T10:00:00Z"),
        record("FY", "assets", "200.000", "2023-11-03T10:05:00Z"),
    ]);

    derive(&store, &config(), now()).expect("derive");

    let rows = gpa_rows(&store);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].inputs_sha256, BASE_SHA);
    assert_close(rows[0].value, 0.2);
}

#[test]
fn an_empty_or_thirty_digit_value_gives_no_row_and_counts_each_run() {
    for bad in ["", "100000000000000000000000000000"] {
        let store = store_with(&base_with_revenue(bad));

        let first = derive(&store, &config(), now()).expect("derive");
        let second = derive(&store, &config(), now()).expect("second derive");

        assert_eq!(gpa_rows(&store), Vec::<FeatureRow>::new(), "value {bad:?}");
        assert_eq!(first.skipped, 1, "value {bad:?}");
        assert_eq!(first.features, 0, "value {bad:?}");
        assert_eq!(second.skipped, 1, "value {bad:?}");
    }
}

#[test]
fn a_revenue_record_without_value_or_period_end_gives_no_row_and_counts() {
    for missing in ["value", "period_end"] {
        let mut rows = base();
        rows[0].fields.remove(missing);
        let store = store_with(&rows);

        let report = derive(&store, &config(), now()).expect("derive");

        assert_eq!(
            gpa_rows(&store),
            Vec::<FeatureRow>::new(),
            "missing {missing}"
        );
        assert_eq!(report.skipped, 1, "missing {missing}");
        assert_eq!(report.features, 0, "missing {missing}");
    }
}

#[test]
fn quarterly_other_concept_and_conceptless_bad_values_are_neither_used_nor_counted() {
    let mut rows = base();
    rows.push(record("FY", "net_income", "abc", "2023-11-03T10:00:00Z"));
    rows.push(record("Q1", "revenue", "abc", "2023-11-03T10:00:00Z"));
    let mut conceptless = record("FY", "revenue", "abc", "2023-11-03T10:00:00Z");
    conceptless.external_id = "no-concept".to_string();
    conceptless.fields.remove("concept");
    rows.push(conceptless);
    let store = store_with(&rows);

    let report = derive(&store, &config(), now()).expect("derive");

    let stored = gpa_rows(&store);
    assert_eq!(stored.len(), 1);
    assert_close(stored[0].value, 0.2);
    assert_eq!(report.skipped, 0);
}

#[test]
fn a_later_bad_value_neither_replaces_nor_blocks_the_valid_one() {
    let mut rows = base();
    rows.push(record("FY", "revenue", "abc", "2023-11-03T11:00:00Z"));
    let store = store_with(&rows);

    let report = derive(&store, &config(), now()).expect("derive");

    let stored = gpa_rows(&store);
    assert_eq!(stored.len(), 1);
    assert_close(stored[0].value, 0.2);
    assert_eq!(stored[0].available_at, instant("2023-11-03T10:05:00Z"));
    assert_eq!(report.skipped, 1);
}

#[test]
fn of_two_values_with_one_available_at_the_greater_id_wins() {
    let mut rows = base();
    rows.push(record("FY", "revenue", "110", "2023-11-03T10:00:00Z"));
    let store = store_with(&rows);

    derive(&store, &config(), now()).expect("derive");

    let stored = gpa_rows(&store);
    assert_eq!(stored.len(), 1);
    assert_close(stored[0].value, 0.25);
}

#[test]
fn available_at_is_the_latest_of_the_three_inputs() {
    let mut rows = base();
    rows.push(record("FY", "revenue", "110", "2023-11-03T12:00:00Z"));
    let store = store_with(&rows);

    derive(&store, &config(), now()).expect("derive");

    let stored = gpa_rows(&store);
    assert_eq!(stored.len(), 1);
    assert_close(stored[0].value, 0.25);
    assert_eq!(stored[0].available_at, instant("2023-11-03T12:00:00Z"));
}

#[test]
fn a_value_restated_back_stores_no_third_row() {
    let store = store_with(&base());
    let first = derive(&store, &config(), instant("2023-11-03T10:30:00Z")).expect("first");
    assert_eq!(first.features, 1);
    store
        .put_records(&[record("FY", "revenue", "110", "2023-11-03T11:00:00Z")])
        .expect("restated");
    let second = derive(&store, &config(), instant("2023-11-03T11:30:00Z")).expect("second");
    assert_eq!(second.features, 1);
    store
        .put_records(&[record("FY", "revenue", "100", "2023-11-03T12:00:00Z")])
        .expect("restated back");

    let third = derive(&store, &config(), instant("2023-11-03T12:30:00Z")).expect("third");

    assert_eq!(third.features, 0);
    assert_eq!(gpa_rows(&store).len(), 2);
}

#[test]
fn a_record_available_exactly_at_now_is_not_read() {
    let store = store_with(&base());

    let at = derive(&store, &config(), instant("2023-11-03T10:05:00Z")).expect("at");

    assert_eq!(at.features, 0);
    assert_eq!(gpa_rows(&store), Vec::<FeatureRow>::new());

    let after = derive(&store, &config(), instant("2023-11-03T10:05:01Z")).expect("after");

    assert_eq!(after.features, 1);
    assert_eq!(gpa_rows(&store).len(), 1);
}

#[test]
fn rows_of_two_periods_are_stored_in_period_end_order() {
    let at = "2023-11-03T10:00:00Z";
    let store = store_with(&[
        record_for("2023-09-30", "FY", "revenue", "100", at),
        record_for("2023-09-30", "FY", "cost_of_revenue", "60", at),
        record_for("2023-09-30", "FY", "assets", "200", at),
        record_for("2022-09-30", "FY", "revenue", "100", at),
        record_for("2022-09-30", "FY", "cost_of_revenue", "60", at),
        record_for("2022-09-30", "FY", "assets", "200", at),
    ]);

    derive(&store, &config(), now()).expect("derive");

    let stored = gpa_rows(&store);
    assert_eq!(stored.len(), 2);
    let older = stored
        .iter()
        .find(|r| r.period == "2022-09-30")
        .expect("2022");
    let newer = stored
        .iter()
        .find(|r| r.period == "2023-09-30")
        .expect("2023");
    assert!(older.id < newer.id, "{} !< {}", older.id, newer.id);
}

#[test]
fn negative_assets_give_no_row_and_no_count() {
    let mut rows = base();
    rows[2] = record("FY", "assets", "-5", "2023-11-03T10:05:00Z");
    let store = store_with(&rows);

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!(gpa_rows(&store), Vec::<FeatureRow>::new());
    assert_eq!(report.skipped, 0);
    assert_eq!(report.features, 0);
}
