//! R-728: `derive` stores the `gpa` feature from the latest annual fundamentals.
//! Digest items: S163-D11, S163-F11 (GP = revenue - cost_of_revenue, scaled by assets),
//! S163-X09, S163-X10 (annual data only); put_features, records_before (store).
//! The record fields `concept` and `value` are assumed names (see the report).

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{FeatureRow, NewRecord, RecordKind};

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

/// A fundamental record of AAPL for the period ending 2023-09-30.
fn fundamental(fiscal_period: &str, concept: &str, number: &str, available: &str) -> NewRecord {
    NewRecord {
        source: "xbrl".to_string(),
        kind: RecordKind::Fundamental,
        external_id: format!("{fiscal_period}-{concept}-{number}-{available}"),
        entity: "AAPL".to_string(),
        published_at: None,
        received_at: instant(available),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([
            ("fiscal_period".to_string(), fiscal_period.to_string()),
            ("period_end".to_string(), "2023-09-30".to_string()),
            ("concept".to_string(), concept.to_string()),
            ("value".to_string(), number.to_string()),
        ]),
    }
}

/// The three annual records of R-728: revenue 100, cost 60, assets `assets`.
fn annual(assets: &str) -> Vec<NewRecord> {
    vec![
        fundamental("FY", "revenue", "100", "2023-11-03T10:00:00Z"),
        fundamental("FY", "cost_of_revenue", "60", "2023-11-03T10:00:00Z"),
        fundamental("FY", "assets", assets, "2023-11-03T10:05:00Z"),
    ]
}

fn store_with(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    store.put_records(rows).expect("records");
    store
}

fn gpa_rows(store: &Store) -> Vec<FeatureRow> {
    store.features_known("AAPL", "gpa", None).expect("features")
}

/// The largest difference allowed between a stored f64 `gpa` and its expected value.
const TOL: f64 = 1e-12;

#[test]
fn annual_revenue_cost_and_assets_give_one_gpa_row() {
    let store = store_with(&annual("200"));

    let report = derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("derive");

    let rows = gpa_rows(&store);
    assert_eq!(rows.len(), 1);
    assert!((rows[0].value - 0.2).abs() < TOL, "{}", rows[0].value);
    assert_eq!(rows[0].period, "2023-09-30");
    assert_eq!(rows[0].available_at, instant("2023-11-03T10:05:00Z"));
    assert_eq!(report.features, 1);
}

#[test]
fn later_revenue_adds_a_row_and_keeps_the_first() {
    let store = store_with(&annual("200"));
    derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("first derive");
    let restated = fundamental("FY", "revenue", "110", "2023-12-01T09:00:00Z");
    store.put_records(&[restated]).expect("restated");

    derive(&store, &config(), instant("2023-12-02T00:00:00Z")).expect("second derive");

    let rows = gpa_rows(&store);
    assert_eq!(rows.len(), 2);
    assert!((rows[0].value - 0.2).abs() < TOL, "{}", rows[0].value);
    assert_eq!(rows[0].available_at, instant("2023-11-03T10:05:00Z"));
    assert!((rows[1].value - 0.25).abs() < TOL, "{}", rows[1].value);
    assert_eq!(rows[1].available_at, instant("2023-12-01T09:00:00Z"));
}

#[test]
fn zero_assets_give_no_row() {
    let store = store_with(&annual("0"));

    let report = derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("derive");

    assert_eq!(gpa_rows(&store), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
}

#[test]
fn a_period_without_cost_of_revenue_gives_no_row() {
    let store = store_with(&[
        fundamental("FY", "revenue", "100", "2023-11-03T10:00:00Z"),
        fundamental("FY", "assets", "200", "2023-11-03T10:05:00Z"),
    ]);

    let report = derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("derive");

    assert_eq!(gpa_rows(&store), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
}

#[test]
fn quarterly_rows_are_not_used() {
    let mut rows = annual("200");
    rows.push(fundamental("Q1", "revenue", "400", "2023-12-01T09:00:00Z"));
    let store = store_with(&rows);

    derive(&store, &config(), instant("2023-12-02T00:00:00Z")).expect("derive");

    let stored = gpa_rows(&store);
    assert_eq!(stored.len(), 1);
    assert!((stored[0].value - 0.2).abs() < TOL, "{}", stored[0].value);
}

#[test]
fn a_value_that_is_not_a_number_counts_in_skipped() {
    let store = store_with(&[fundamental("FY", "revenue", "n/a", "2023-11-03T10:00:00Z")]);

    let report = derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("derive");

    assert_eq!(report.skipped, 1);
    assert_eq!(report.features, 0);
}
