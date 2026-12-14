//! R-729: `derive` stores `sim_cosine` against the prior-year report of the same form.
//! Digest items: S165-F01, S165-F02, S165-X03 (cosine of the term counts of two reports of one
//! form, 350 to 380 days apart); architecture 6.8 rows `sim_cosine` and "Document readers".
//! `form` and `period_end` are fields of the `filing` record; the text is the `document` record.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{FeatureRow, NewPayload, NewRecord, RecordKind};
use rust_decimal::prelude::FromPrimitive;
use rust_decimal::Decimal;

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

/// One report of AAPL: the `filing` record (`form`, `period_end`) and the `document` record of
/// its text, both with `external_id`; the document is available at `available`.
struct Report {
    external_id: &'static str,
    form: &'static str,
    period_end: &'static str,
    text: &'static str,
    available: &'static str,
}

fn record(kind: RecordKind, report: &Report, received_at: &str, sha256: &str) -> NewRecord {
    let fields = match kind {
        RecordKind::Filing => BTreeMap::from([
            ("form".to_string(), report.form.to_string()),
            ("period_end".to_string(), report.period_end.to_string()),
        ]),
        _ => BTreeMap::new(),
    };
    NewRecord {
        source: "edgar".to_string(),
        kind,
        external_id: report.external_id.to_string(),
        entity: "AAPL".to_string(),
        published_at: None,
        received_at: instant(received_at),
        payload_sha256: sha256.to_string(),
        fields,
    }
}

fn store_with(reports: &[Report]) -> Store {
    let store = Store::open_in_memory().expect("store");
    for (index, report) in reports.iter().enumerate() {
        let sha256 = format!("{index:064x}");
        store
            .put_payload(&NewPayload {
                sha256: &sha256,
                source: "edgar",
                request_key: report.external_id,
                received_at: instant(report.available),
                body: report.text.as_bytes(),
            })
            .expect("payload");
        let earlier = instant(report.available) - chrono::Duration::hours(1);
        let filing = record(RecordKind::Filing, report, &earlier.to_rfc3339(), &sha256);
        let document = record(RecordKind::Document, report, report.available, &sha256);
        store.put_records(&[filing, document]).expect("records");
    }
    store
}

fn sim_rows(store: &Store) -> Vec<FeatureRow> {
    store
        .features_known("AAPL", "sim_cosine", None)
        .expect("features")
}

const Q1_2023: Report = Report {
    external_id: "aapl-2023q1",
    form: "10-Q",
    period_end: "2023-03-31",
    text: "alpha beta beta",
    available: "2023-05-05T10:00:00Z",
};
const Q1_2024: Report = Report {
    external_id: "aapl-2024q1",
    form: "10-Q",
    period_end: "2024-03-31",
    text: "alpha beta gamma",
    available: "2024-05-03T10:00:00Z",
};

#[test]
fn a_10q_against_the_10q_a_year_earlier_gives_one_row_for_the_later_filing() {
    let store = store_with(&[Q1_2023, Q1_2024]);

    let report = derive(&store, &config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    let rows = sim_rows(&store);
    assert_eq!(rows.len(), 1);
    // 3 / sqrt(5 * 3) = 0.7745966692414834; the tolerance is the 16 digits the requirement states.
    let value = Decimal::from_f64(rows[0].value).expect("a finite value");
    let expected = Decimal::new(7_745_966_692_414_834, 16);
    assert!((value - expected).abs() < Decimal::new(1, 15), "{value}");
    assert_eq!(rows[0].period, "aapl-2024q1");
    assert_eq!(rows[0].available_at, instant("2024-05-03T10:00:00Z"));
    assert_eq!(report.features, 1);
}

#[test]
fn a_prior_report_of_another_form_gives_no_row() {
    let prior = Report {
        form: "10-K",
        ..Q1_2023
    };
    let store = store_with(&[prior, Q1_2024]);

    let report = derive(&store, &config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    assert_eq!(sim_rows(&store), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
}

#[test]
fn a_prior_report_300_days_earlier_gives_no_row() {
    let prior = Report {
        external_id: "aapl-2023q2",
        period_end: "2023-06-05",
        ..Q1_2023
    };
    let store = store_with(&[prior, Q1_2024]);

    let report = derive(&store, &config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    assert_eq!(sim_rows(&store), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
}

#[test]
fn a_filing_of_a_form_other_than_10k_and_10q_gives_no_row() {
    let prior = Report {
        form: "8-K",
        ..Q1_2023
    };
    let later = Report {
        form: "8-K",
        ..Q1_2024
    };
    let store = store_with(&[prior, later]);

    let report = derive(&store, &config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    assert_eq!(sim_rows(&store), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
}

/// Stores a later version of the `filing` record of `report`, received at `received_at`, with
/// `fields`; `sha256` is the payload of `report` in `store_with`.
fn put_later_filing(
    store: &Store,
    report: &Report,
    received_at: &str,
    sha256: &str,
    fields: BTreeMap<String, String>,
) {
    let mut filing = record(RecordKind::Filing, report, received_at, sha256);
    filing.fields = fields;
    store.put_records(&[filing]).expect("records");
}

#[test]
fn a_later_version_of_the_filing_without_form_gives_no_row_and_no_count() {
    let store = store_with(&[Q1_2023, Q1_2024]);
    let fields = BTreeMap::from([("period_end".to_string(), "2024-03-31".to_string())]);
    put_later_filing(
        &store,
        &Q1_2024,
        "2024-05-03T11:00:00Z",
        &format!("{:064x}", 1),
        fields,
    );

    let report = derive(&store, &config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    assert_eq!(sim_rows(&store), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
    assert_eq!(report.skipped, 0);
}

/// A `period_end` is read only as exactly `YYYY-MM-DD` with a valid date: chrono's `%Y-%m-%d`
/// alone also reads `2024-3-31`, `+2024-03-31` and `24-03-31`.
#[test]
fn a_later_version_of_the_filing_with_a_bad_period_end_gives_no_row_and_no_count() {
    let bad = [
        "2024-3-31",
        "+2024-03-31",
        "24-03-31",
        "2024/03/31",
        "2024-02-30",
    ];
    for period_end in bad {
        let store = store_with(&[Q1_2023, Q1_2024]);
        let fields = BTreeMap::from([
            ("form".to_string(), "10-Q".to_string()),
            ("period_end".to_string(), period_end.to_string()),
        ]);
        put_later_filing(
            &store,
            &Q1_2024,
            "2024-05-03T11:00:00Z",
            &format!("{:064x}", 1),
            fields,
        );

        let report = derive(&store, &config(), instant("2024-05-04T00:00:00Z")).expect("derive");

        assert_eq!(sim_rows(&store), Vec::<FeatureRow>::new(), "{period_end}");
        assert_eq!(report.features, 0, "{period_end}");
        assert_eq!(report.skipped, 0, "{period_end}");
    }
}
