//! R-734: `derive` maps a record's entity to a configured stock by symbol or by CIK without
//! leading zeros. Digest items: none; decision D-138 (`[[stocks]]` holds the symbol and the CIK).
//! The record fields `concept` and `value` are assumed names, as in `derive_gpa.rs`.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{FeatureRow, NewPayload, NewRecord, RecordKind};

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

/// A fundamental annual record of `entity` for the period ending 2023-09-30.
fn fundamental(entity: &str, concept: &str, number: &str) -> NewRecord {
    NewRecord {
        source: "xbrl".to_string(),
        kind: RecordKind::Fundamental,
        external_id: format!("{entity}-{concept}"),
        entity: entity.to_string(),
        published_at: None,
        received_at: instant("2023-11-03T10:00:00Z"),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([
            ("fiscal_period".to_string(), "FY".to_string()),
            ("period_end".to_string(), "2023-09-30".to_string()),
            ("concept".to_string(), concept.to_string()),
            ("value".to_string(), number.to_string()),
        ]),
    }
}

/// Revenue 100, cost 60, assets 200 (gpa 0.2) under `entity`.
fn annual(entity: &str) -> Vec<NewRecord> {
    vec![
        fundamental(entity, "revenue", "100"),
        fundamental(entity, "cost_of_revenue", "60"),
        fundamental(entity, "assets", "200"),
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

/// The largest difference allowed between a stored f64 `gpa` and its expected value.
const TOL: f64 = 1e-12;

#[test]
fn a_cik_with_leading_zeros_maps_to_the_configured_symbol() {
    let store = store_with(&annual("0000320193"));

    let report = derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("derive");

    let rows = gpa_rows(&store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert!((rows[0].value - 0.2).abs() < TOL, "{}", rows[0].value);
    assert_eq!(report.features, 1);
    assert_eq!(report.skipped, 0);
}

#[test]
fn a_cik_without_leading_zeros_maps_to_the_configured_symbol() {
    let store = store_with(&annual("320193"));

    let report = derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("derive");

    let rows = gpa_rows(&store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert!((rows[0].value - 0.2).abs() < TOL, "{}", rows[0].value);
    assert_eq!(report.features, 1);
}

#[test]
fn an_unconfigured_cik_produces_no_feature_and_counts_in_skipped() {
    let store = store_with(&[fundamental("999", "revenue", "100")]);

    let report = derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("derive");

    assert_eq!(gpa_rows(&store, "999"), Vec::<FeatureRow>::new());
    assert_eq!(gpa_rows(&store, "AAPL"), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
    assert_eq!(report.skipped, 1);
}

// Passes on the current code: the entity equal to the symbol is already used as is.
#[test]
fn an_entity_equal_to_the_symbol_is_used_as_is() {
    let store = store_with(&annual("AAPL"));

    let report = derive(&store, &config(), instant("2023-11-04T00:00:00Z")).expect("derive");

    let rows = gpa_rows(&store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert!((rows[0].value - 0.2).abs() < TOL, "{}", rows[0].value);
    assert_eq!(report.features, 1);
    assert_eq!(report.skipped, 0);
}

/// The CIK of AAPL with leading zeros, as EDGAR writes it.
const AAPL_CIK: &str = "0000320193";

/// A 10-Q report of `AAPL_CIK`: the `filing` record (`form`, `period_end`) or the `document`
/// record of its text, as in `derive_sim_cosine.rs`.
fn report_record(
    kind: RecordKind,
    external_id: &str,
    period_end: &str,
    received_at: DateTime<Utc>,
    sha256: &str,
) -> NewRecord {
    let fields = match kind {
        RecordKind::Filing => BTreeMap::from([
            ("form".to_string(), "10-Q".to_string()),
            ("period_end".to_string(), period_end.to_string()),
        ]),
        _ => BTreeMap::new(),
    };
    NewRecord {
        source: "edgar".to_string(),
        kind,
        external_id: external_id.to_string(),
        entity: AAPL_CIK.to_string(),
        published_at: None,
        received_at,
        payload_sha256: sha256.to_string(),
        fields,
    }
}

/// Stores the payload `sha256` of `text` and the filing and document records of one 10-Q
/// report under `AAPL_CIK`; the filing is available one hour before the document.
fn put_report(
    store: &Store,
    sha256: &str,
    external_id: &str,
    period_end: &str,
    text: &str,
    available: &str,
) {
    store
        .put_payload(&NewPayload {
            sha256,
            source: "edgar",
            request_key: external_id,
            received_at: instant(available),
            body: text.as_bytes(),
        })
        .expect("payload");
    let earlier = instant(available) - chrono::Duration::hours(1);
    let filing = report_record(RecordKind::Filing, external_id, period_end, earlier, sha256);
    let document = report_record(
        RecordKind::Document,
        external_id,
        period_end,
        instant(available),
        sha256,
    );
    store.put_records(&[filing, document]).expect("records");
}

#[test]
fn filing_and_document_records_under_a_cik_give_a_sim_cosine_row_for_the_symbol() {
    let store = Store::open_in_memory().expect("store");
    let first = "1".repeat(64);
    let second = "2".repeat(64);
    put_report(
        &store,
        &first,
        "aapl-2023q1",
        "2023-03-31",
        "alpha beta beta",
        "2023-05-05T10:00:00Z",
    );
    put_report(
        &store,
        &second,
        "aapl-2024q1",
        "2024-03-31",
        "alpha beta gamma",
        "2024-05-03T10:00:00Z",
    );

    let report = derive(&store, &config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    let rows = store
        .features_known("AAPL", "sim_cosine", None)
        .expect("features");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].period, "aapl-2024q1");
    assert_eq!(report.features, 1);
}
