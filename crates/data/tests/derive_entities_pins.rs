//! R-1003: `derive` maps a `fundamental`, a `filing` and a `document` record to a stock by
//! symbol, then by CIK without leading zeros on both sides; it counts every unmapped
//! `fundamental` record in `skipped` at every run, no unmapped `filing` or `document` record,
//! and leaves the entity of a headline document as stored. Digest items: none (D-316, D-317,
//! D-138). Pins the behaviour as built; `derive_entities.rs` is not edited.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{DocumentScope, FeatureRow, NewPayload, NewRecord, RecordKind};

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"MSFT\"\nasset_class = \"equity\"\nshortable = true\n\n";

fn config_with(stocks: &str) -> Config {
    parse(&format!("{UNIVERSE}{stocks}")).expect("config parses")
}

/// The config `K`: AAPL (cik `0000320193`) and MSFT (cik `789019`).
fn config() -> Config {
    config_with(
        "[[stocks]]\nsymbol = \"AAPL\"\ncik = \"0000320193\"\nsic = 3571\n\n\
[[stocks]]\nsymbol = \"MSFT\"\ncik = \"789019\"\nsic = 7372\n",
    )
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn fundamental_now() -> DateTime<Utc> {
    instant("2023-11-04T00:00:00Z")
}

fn report_now() -> DateTime<Utc> {
    instant("2024-05-04T00:00:00Z")
}

/// A fundamental record of `entity` with the given period fields.
fn fundamental(entity: &str, period: &str, concept: &str, number: &str) -> NewRecord {
    NewRecord {
        source: "xbrl".to_string(),
        kind: RecordKind::Fundamental,
        external_id: format!("{entity}-{period}-{concept}"),
        entity: entity.to_string(),
        published_at: None,
        received_at: instant("2023-11-03T10:00:00Z"),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([
            ("fiscal_period".to_string(), period.to_string()),
            ("period_end".to_string(), "2023-09-30".to_string()),
            ("concept".to_string(), concept.to_string()),
            ("value".to_string(), number.to_string()),
        ]),
    }
}

/// The annual set of `entity`: revenue 100, cost 60, assets 200 (gpa 0.2).
fn annual(entity: &str) -> Vec<NewRecord> {
    vec![
        fundamental(entity, "FY", "revenue", "100"),
        fundamental(entity, "FY", "cost_of_revenue", "60"),
        fundamental(entity, "FY", "assets", "200"),
    ]
}

fn store_with(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    store.put_records(rows).expect("records");
    store
}

fn gpa_rows(store: &Store, symbol: &str) -> Vec<FeatureRow> {
    store.features_known(symbol, "gpa", None).expect("features")
}

fn sim_rows(store: &Store, symbol: &str) -> Vec<FeatureRow> {
    store
        .features_known(symbol, "sim_cosine", None)
        .expect("features")
}

/// Tolerance for a stored f64 `gpa` (R-1003 case 1).
const GPA_TOL: f64 = 1e-12;
/// Tolerance for a stored f64 `sim_cosine` (R-1003 case 4).
const SIM_TOL: f64 = 1e-9;

fn assert_one_gpa(store: &Store, symbol: &str) {
    let rows = gpa_rows(store, symbol);
    assert_eq!(rows.len(), 1);
    assert!((rows[0].value - 0.2).abs() < GPA_TOL, "{}", rows[0].value);
}

/// Puts the payload, the filing record and the document record of one 10-Q report of `entity`.
fn put_report(
    store: &Store,
    entity: &str,
    external_id: &str,
    period_end: &str,
    text: &str,
    available: &str,
) {
    let sha256 = format!(
        "{:0>64x}",
        external_id.bytes().map(u128::from).sum::<u128>()
    );
    store
        .put_payload(&NewPayload {
            sha256: &sha256,
            source: "edgar",
            request_key: external_id,
            received_at: instant(available),
            body: text.as_bytes(),
        })
        .expect("payload");
    let record =
        |kind: RecordKind, received_at: DateTime<Utc>, fields: BTreeMap<String, String>| {
            NewRecord {
                source: "edgar".to_string(),
                kind,
                external_id: external_id.to_string(),
                entity: entity.to_string(),
                published_at: None,
                received_at,
                payload_sha256: sha256.clone(),
                fields,
            }
        };
    let filing = record(
        RecordKind::Filing,
        instant(available) - chrono::Duration::hours(1),
        BTreeMap::from([
            ("form".to_string(), "10-Q".to_string()),
            ("period_end".to_string(), period_end.to_string()),
        ]),
    );
    let document = record(RecordKind::Document, instant(available), BTreeMap::new());
    store.put_records(&[filing, document]).expect("records");
}

/// The reports `p` (2023) and `c` (2024) of R-1003, under the given entities.
fn put_pair(store: &Store, p_entity: &str, c_entity: &str) {
    put_report(
        store,
        p_entity,
        "p",
        "2023-03-31",
        "alpha beta beta",
        "2023-05-05T10:00:00Z",
    );
    put_report(
        store,
        c_entity,
        "c",
        "2024-03-31",
        "alpha beta gamma",
        "2024-05-03T10:00:00Z",
    );
}

#[test]
fn the_annual_set_of_a_bare_cik_maps_to_the_symbol() {
    let store = store_with(&annual("320193"));

    let report = derive(&store, &config(), fundamental_now()).expect("derive");

    assert_one_gpa(&store, "AAPL");
    assert_eq!(report.skipped, 0);
}

#[test]
fn the_annual_set_of_a_cik_with_four_leading_zeros_maps_to_the_symbol() {
    let store = store_with(&annual("0000320193"));

    let report = derive(&store, &config(), fundamental_now()).expect("derive");

    assert_one_gpa(&store, "AAPL");
    assert_eq!(report.skipped, 0);
}

#[test]
fn the_annual_set_of_a_cik_with_two_leading_zeros_maps_to_the_symbol() {
    let store = store_with(&annual("00320193"));

    let report = derive(&store, &config(), fundamental_now()).expect("derive");

    assert_one_gpa(&store, "AAPL");
    assert_eq!(report.skipped, 0);
}

#[test]
fn unmapped_fundamental_records_count_in_skipped_at_every_run() {
    let mut rows = annual("999");
    rows.push(fundamental("GOOG", "Q1", "eps", "1"));
    rows.push(fundamental("aapl", "FY", "revenue", "100"));
    let store = store_with(&rows);

    let first = derive(&store, &config(), fundamental_now()).expect("derive");
    let second = derive(&store, &config(), fundamental_now()).expect("derive");

    assert_eq!(first.features, 0);
    assert_eq!(first.skipped, 5);
    assert_eq!(second.skipped, 5);
    assert_eq!(gpa_rows(&store, "999"), Vec::<FeatureRow>::new());
    assert_eq!(gpa_rows(&store, "GOOG"), Vec::<FeatureRow>::new());
    assert_eq!(gpa_rows(&store, "aapl"), Vec::<FeatureRow>::new());
    assert_eq!(gpa_rows(&store, "AAPL"), Vec::<FeatureRow>::new());
}

#[test]
fn an_unmapped_fundamental_record_stops_no_mapped_one() {
    let mut rows = annual("999");
    rows.extend(annual("AAPL"));
    let store = store_with(&rows);

    let report = derive(&store, &config(), fundamental_now()).expect("derive");

    assert_one_gpa(&store, "AAPL");
    assert_eq!(report.skipped, 3);
    assert_eq!(gpa_rows(&store, "999"), Vec::<FeatureRow>::new());
}

#[test]
fn unmapped_filing_and_document_records_are_not_counted_in_skipped() {
    let store = Store::open_in_memory().expect("store");
    put_report(
        &store,
        "999",
        "w",
        "2023-03-31",
        "alpha beta beta",
        "2023-05-05T10:00:00Z",
    );
    put_report(
        &store,
        "999",
        "x",
        "2024-03-31",
        "alpha beta gamma",
        "2024-05-03T10:00:00Z",
    );

    let report = derive(&store, &config(), report_now()).expect("derive");

    assert_eq!(report.documents, 2);
    assert_eq!(report.features, 0);
    assert_eq!(report.skipped, 0);
    assert_eq!(sim_rows(&store, "999"), Vec::<FeatureRow>::new());
    assert_eq!(sim_rows(&store, "AAPL"), Vec::<FeatureRow>::new());
}

#[test]
fn a_report_under_the_symbol_and_one_under_the_cik_give_one_sim_cosine_row() {
    let store = Store::open_in_memory().expect("store");
    put_pair(&store, "AAPL", "0000320193");

    derive(&store, &config(), report_now()).expect("derive");

    let rows = sim_rows(&store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].period, "c");
    assert!(
        (rows[0].value - 0.7745966692414834).abs() < SIM_TOL,
        "{}",
        rows[0].value
    );
    assert_eq!(sim_rows(&store, "0000320193"), Vec::<FeatureRow>::new());
}

#[test]
fn a_report_under_a_bare_cik_and_one_under_the_symbol_give_one_sim_cosine_row() {
    let store = Store::open_in_memory().expect("store");
    put_pair(&store, "320193", "AAPL");

    derive(&store, &config(), report_now()).expect("derive");

    let rows = sim_rows(&store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].period, "c");
}

#[test]
fn two_stocks_of_one_cik_map_to_the_first_in_config_order() {
    let shared = config_with(
        "[[stocks]]\nsymbol = \"MSFT\"\ncik = \"320193\"\nsic = 7372\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n",
    );
    let by_cik = store_with(&annual("320193"));
    let by_symbol = store_with(&annual("AAPL"));

    let report = derive(&by_cik, &shared, fundamental_now()).expect("derive");
    derive(&by_symbol, &shared, fundamental_now()).expect("derive");

    assert_one_gpa(&by_cik, "MSFT");
    assert_eq!(gpa_rows(&by_cik, "AAPL"), Vec::<FeatureRow>::new());
    assert_eq!(report.skipped, 0);
    assert_one_gpa(&by_symbol, "AAPL");
}

#[test]
fn a_headline_keeps_the_entity_as_stored() {
    let headline = NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: "h1".to_string(),
        entity: "0000320193".to_string(),
        published_at: None,
        received_at: instant("2023-11-03T10:00:00Z"),
        payload_sha256: "h".repeat(64),
        fields: BTreeMap::from([("text".to_string(), "alpha".to_string())]),
    };
    let store = store_with(&[headline]);

    derive(&store, &config(), fundamental_now()).expect("derive");

    let scope = |entity| DocumentScope {
        kind: RecordKind::Headline,
        entity: Some(entity),
        available_from: None,
        cut: instant("2030-01-01T00:00:00Z"),
        known_by: None,
    };
    let stored = store.documents_of(&scope("0000320193")).expect("documents");
    assert_eq!(stored.len(), 1);
    assert_eq!(stored[0].entity, "0000320193");
    assert_eq!(
        store.documents_of(&scope("AAPL")).expect("documents").len(),
        0
    );
}

fn zero_cik_config() -> Config {
    config_with("[[stocks]]\nsymbol = \"AAPL\"\ncik = \"0\"\nsic = 3571\n")
}

#[test]
fn the_empty_entity_is_unmapped_for_a_stock_with_cik_zero() {
    let store = store_with(&annual(""));

    let report = derive(&store, &zero_cik_config(), fundamental_now()).expect("derive");

    assert_eq!(gpa_rows(&store, "AAPL"), Vec::<FeatureRow>::new());
    assert_eq!(report.skipped, 3);
}

#[test]
fn the_entity_zero_maps_to_a_stock_with_cik_zero() {
    let store = store_with(&annual("0"));

    let report = derive(&store, &zero_cik_config(), fundamental_now()).expect("derive");

    assert_one_gpa(&store, "AAPL");
    assert_eq!(report.skipped, 0);
}

#[test]
fn the_entity_three_zeros_maps_to_a_stock_with_cik_zero() {
    let store = store_with(&annual("000"));

    let report = derive(&store, &zero_cik_config(), fundamental_now()).expect("derive");

    assert_one_gpa(&store, "AAPL");
    assert_eq!(report.skipped, 0);
}
