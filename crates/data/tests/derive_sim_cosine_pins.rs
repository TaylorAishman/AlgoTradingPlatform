//! R-995: `derive` takes as `D_2` of `sim_cosine` the last earlier document of a filing of the
//! same form whose `period_end` is 350 to 380 days earlier (both bounds included), reads a
//! filing record only when it is available before `now`, and stores no row and no count for a
//! document without a usable filing record.
//! Digest items: S165-X03 (cosine of two reports of one form, a year apart); derive, parse,
//! open_in_memory, put_records, put_payload, features_known, FeatureRow; D-314.

use std::collections::BTreeMap;

use chrono::{DateTime, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{FeatureRow, NewPayload, NewRecord, RecordKind};

/// The largest difference allowed between the stored f64 and the 16-digit value of R-995 (6).
const TOL: f64 = 1e-9;

/// The `inputs_sha256` of R-995 (2): the SHA-256 of the two `text_sha256` values and a line feed.
const PAIR_SHA: &str = "fbc86941da8ccd6aad9cb639262dd1571fe63b0cfbe57e079109c3c31b7eb762";

fn config() -> Config {
    parse(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"MSFT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n",
    )
    .expect("config parses")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn now() -> DateTime<Utc> {
    instant("2024-05-04T00:00:00Z")
}

#[derive(Clone, Copy)]
struct Report {
    external_id: &'static str,
    form: &'static str,
    period_end: &'static str,
    text: &'static str,
    available: &'static str,
}

const P: Report = Report {
    external_id: "p",
    form: "10-Q",
    period_end: "2023-03-31",
    text: "alpha beta beta",
    available: "2023-05-05T10:00:00Z",
};
const C: Report = Report {
    external_id: "c",
    form: "10-Q",
    period_end: "2024-03-31",
    text: "alpha beta gamma",
    available: "2024-05-03T10:00:00Z",
};

fn fields_of(form: &str, period_end: &str) -> BTreeMap<String, String> {
    BTreeMap::from([
        ("form".to_string(), form.to_string()),
        ("period_end".to_string(), period_end.to_string()),
    ])
}

fn new_record(
    kind: RecordKind,
    report: &Report,
    entity: &str,
    received_at: &str,
    sha256: &str,
    fields: BTreeMap<String, String>,
) -> NewRecord {
    NewRecord {
        source: "edgar".to_string(),
        kind,
        external_id: report.external_id.to_string(),
        entity: entity.to_string(),
        published_at: None,
        received_at: instant(received_at),
        payload_sha256: sha256.to_string(),
        fields,
    }
}

fn put_payload(store: &Store, report: &Report, sha256: &str) {
    store
        .put_payload(&NewPayload {
            sha256,
            source: "edgar",
            request_key: report.external_id,
            received_at: instant(report.available),
            body: report.text.as_bytes(),
        })
        .expect("payload");
}

/// Puts the payload, the `document` record and, when `filing` is set, a `filing` record of
/// `report` received at `filing_at`, with the fields `filing`.
fn put_parts(
    store: &Store,
    report: &Report,
    entity: &str,
    filing: Option<(&str, BTreeMap<String, String>)>,
) {
    let sha256 = format!(
        "{:064x}",
        report.external_id.len() * 1000 + report.text.len()
    );
    put_payload(store, report, &sha256);
    let document = new_record(
        RecordKind::Document,
        report,
        entity,
        report.available,
        &sha256,
        BTreeMap::new(),
    );
    store.put_records(&[document]).expect("document");
    if let Some((received_at, fields)) = filing {
        let record = new_record(
            RecordKind::Filing,
            report,
            entity,
            received_at,
            &sha256,
            fields,
        );
        store.put_records(&[record]).expect("filing");
    }
}

/// A report with a filing record received one hour before it is available.
fn put_report(store: &Store, report: &Report, entity: &str) {
    let earlier = instant(report.available) - chrono::Duration::hours(1);
    let filing = (
        earlier.to_rfc3339(),
        fields_of(report.form, report.period_end),
    );
    put_parts(store, report, entity, Some((filing.0.as_str(), filing.1)));
}

fn store_with(reports: &[Report]) -> Store {
    let store = Store::open_in_memory().expect("store");
    for report in reports {
        put_report(&store, report, "AAPL");
    }
    store
}

fn put_later_filing(store: &Store, report: &Report, received_at: &str, form: &str, end: &str) {
    let sha256 = format!(
        "{:064x}",
        report.external_id.len() * 1000 + report.text.len()
    );
    let record = new_record(
        RecordKind::Filing,
        report,
        "AAPL",
        received_at,
        &sha256,
        fields_of(form, end),
    );
    store.put_records(&[record]).expect("later filing");
}

fn sim_rows(store: &Store, entity: &str) -> Vec<FeatureRow> {
    store
        .features_known(entity, "sim_cosine", None)
        .expect("features")
}

#[test]
fn a_prior_period_end_350_to_380_days_earlier_gives_a_row_and_349_or_381_gives_none() {
    let table = [
        ("2023-04-16", 1),
        ("2023-04-17", 0),
        ("2023-03-17", 1),
        ("2023-03-16", 0),
    ];
    for (period_end, rows) in table {
        let prior = Report { period_end, ..P };
        let store = store_with(&[prior, C]);

        let report = derive(&store, &config(), now()).expect("derive");

        assert_eq!(sim_rows(&store, "AAPL").len(), rows, "{period_end}");
        assert_eq!(report.features, rows, "{period_end}");
        assert_eq!(report.skipped, 0, "{period_end}");
    }
}

#[test]
fn the_row_hashes_the_two_text_hashes_and_a_second_derive_stores_nothing() {
    let store = store_with(&[P, C]);

    let first = derive(&store, &config(), now()).expect("derive");
    let second = derive(&store, &config(), now()).expect("derive again");

    let rows = sim_rows(&store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].inputs_sha256, PAIR_SHA);
    assert_eq!(first.features, 1);
    assert_eq!(second.features, 0);
}

#[test]
fn a_filing_without_form_without_period_end_or_with_a_bad_date_gives_no_row_and_no_count() {
    let lacking_form = BTreeMap::from([("period_end".to_string(), "2024-03-31".to_string())]);
    let lacking_end = BTreeMap::from([("form".to_string(), "10-Q".to_string())]);
    let variants = [
        ("no form", Some(lacking_form)),
        ("no period_end", Some(lacking_end)),
        ("03/31/2024", Some(fields_of("10-Q", "03/31/2024"))),
        ("no filing record", None),
    ];
    for (label, fields) in variants {
        let store = Store::open_in_memory().expect("store");
        put_report(&store, &P, "AAPL");
        let filing = fields.map(|fields| ("2024-05-03T09:00:00Z", fields));
        put_parts(&store, &C, "AAPL", filing);

        let report = derive(&store, &config(), now()).expect("derive");

        assert_eq!(
            sim_rows(&store, "AAPL"),
            Vec::<FeatureRow>::new(),
            "{label}"
        );
        assert_eq!(report.features, 0, "{label}");
        assert_eq!(report.skipped, 0, "{label}");
    }
}

#[test]
fn a_text_of_three_spaces_gives_no_row_and_no_count() {
    let blank = Report { text: "   ", ..C };
    let store = store_with(&[P, blank]);

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!(sim_rows(&store, "AAPL"), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
    assert_eq!(report.skipped, 0);
}

#[test]
fn the_later_filing_record_of_one_external_id_decides_the_form() {
    let store = store_with(&[P, C]);
    put_later_filing(&store, &C, "2024-05-03T11:00:00Z", "8-K", "2024-03-31");
    let report = derive(&store, &config(), now()).expect("derive");
    assert_eq!(sim_rows(&store, "AAPL"), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);

    let as_8k = Report { form: "8-K", ..C };
    let store = store_with(&[P, as_8k]);
    put_later_filing(&store, &C, "2024-05-03T11:00:00Z", "10-Q", "2024-03-31");
    let report = derive(&store, &config(), now()).expect("derive");
    assert_eq!(sim_rows(&store, "AAPL").len(), 1);
    assert_eq!(report.features, 1);
}

#[test]
fn a_filing_record_available_exactly_at_now_is_not_read_but_one_second_later_it_is() {
    let at_now = "2024-05-04T00:00:00Z";
    let fields = fields_of(C.form, C.period_end);

    let store = Store::open_in_memory().expect("store");
    put_report(&store, &P, "AAPL");
    put_parts(&store, &C, "AAPL", Some((at_now, fields)));
    let report = derive(&store, &config(), now()).expect("derive");
    assert_eq!(sim_rows(&store, "AAPL"), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);

    let report = derive(&store, &config(), instant("2024-05-04T00:00:01Z")).expect("derive");
    assert_eq!(sim_rows(&store, "AAPL").len(), 1);
    assert_eq!(report.features, 1);
}

#[test]
fn the_last_earlier_document_in_the_window_is_d_2() {
    let middle = Report {
        external_id: "p2",
        period_end: "2023-04-16",
        text: "gamma gamma",
        available: "2023-06-01T10:00:00Z",
        ..P
    };
    let store = store_with(&[P, middle, C]);

    let report = derive(&store, &config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    let rows = sim_rows(&store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].period, "c");
    // 2 / (sqrt(3) * 2) = 0.5773502691896258, the cosine against `gamma gamma`.
    assert!(
        (rows[0].value - 0.577_350_269_189_625_8).abs() < TOL,
        "{}",
        rows[0].value
    );
    assert_eq!(report.features, 1);
}

#[test]
fn a_prior_document_available_after_the_later_one_is_not_d_2() {
    let late = Report {
        available: "2024-06-01T10:00:00Z",
        ..P
    };
    let store = store_with(&[late, C]);

    let report = derive(&store, &config(), instant("2024-07-01T00:00:00Z")).expect("derive");

    assert_eq!(sim_rows(&store, "AAPL"), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
}

#[test]
fn reports_of_a_universe_symbol_that_is_no_stock_give_no_row() {
    let store = Store::open_in_memory().expect("store");
    put_report(&store, &P, "MSFT");
    put_report(&store, &C, "MSFT");

    let report = derive(&store, &config(), now()).expect("derive");

    assert_eq!(sim_rows(&store, "MSFT"), Vec::<FeatureRow>::new());
    assert_eq!(report.features, 0);
}
