//! R-1004: `derive` refuses a `period_end` that does not format back unchanged, and marks a
//! headline stale only when its novelty is below 0.75.
//! Digest items: S165-X03 (prior-year report by `period_end`), S167-C033 and S167-F13 (novelty
//! threshold 0.75 of a headline against the prior five sessions).

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::derive;
use pt_store::db::Store;
use pt_store::pit::{DocumentQuery, DocumentRow, FeatureRow, NewPayload, NewRecord, RecordKind};

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn filing_config() -> Config {
    parse(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"MSFT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n",
    )
    .expect("config parses")
}

fn headline_config() -> Config {
    parse("[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n")
        .expect("config parses")
}

/// One report of AAPL: `external_id`, `period_end`, text and the instant it is available.
struct Report {
    external_id: &'static str,
    period_end: &'static str,
    text: &'static str,
    available: &'static str,
}

fn record(kind: RecordKind, report: &Report, received_at: DateTime<Utc>, sha: &str) -> NewRecord {
    let fields = match kind {
        RecordKind::Filing => BTreeMap::from([
            ("form".to_string(), "10-Q".to_string()),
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
        received_at,
        payload_sha256: sha.to_string(),
        fields,
    }
}

fn filing_store(reports: &[Report]) -> Store {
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
        let available = instant(report.available);
        let filing = record(
            RecordKind::Filing,
            report,
            available - chrono::Duration::hours(1),
            &sha256,
        );
        let document = record(RecordKind::Document, report, available, &sha256);
        store.put_records(&[filing, document]).expect("records");
    }
    store
}

fn sim_rows(store: &Store) -> Vec<FeatureRow> {
    store
        .features_known("AAPL", "sim_cosine", None)
        .expect("features")
}

const PRIOR: Report = Report {
    external_id: "p",
    period_end: "2023-03-31",
    text: "alpha beta beta",
    available: "2023-05-05T10:00:00Z",
};
const CURRENT: Report = Report {
    external_id: "c",
    period_end: "2024-03-31",
    text: "alpha beta gamma",
    available: "2024-05-03T10:00:00Z",
};

#[test]
fn a_period_end_that_does_not_format_back_unchanged_gives_no_row_and_no_count() {
    // `%Y-%m-%d` reads `+2024-3-31` as 2024-03-31, but it formats back as `2024-03-31`.
    let odd = Report {
        period_end: "+2024-3-31",
        ..CURRENT
    };
    let store = filing_store(&[PRIOR, odd]);

    let report = derive(&store, &filing_config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    assert_eq!(sim_rows(&store), Vec::<FeatureRow>::new());
    assert_eq!(report.skipped, 0);
}

#[test]
fn the_same_period_end_written_as_ten_plain_characters_gives_one_row() {
    let store = filing_store(&[PRIOR, CURRENT]);

    derive(&store, &filing_config(), instant("2024-05-04T00:00:00Z")).expect("derive");

    let rows = sim_rows(&store);
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].period, "c");
    assert_eq!(rows[0].available_at, instant("2024-05-03T10:00:00Z"));
}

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

fn headline_store(second_text: &str) -> Store {
    let store = Store::open_in_memory().expect("store");
    let sessions = ["2024-03-01", "2024-03-04", "2024-03-05"]
        .map(|text| text.parse::<NaiveDate>().expect("date"));
    store.put_sessions(&sessions).expect("sessions");
    store
        .put_records(&[
            headline("AAPL", "alpha beta gamma delta", "2024-03-01T15:00:00Z"),
            headline("AAPL", second_text, "2024-03-04T15:00:00Z"),
        ])
        .expect("records");
    store
}

fn second_document(store: &Store) -> DocumentRow {
    let query = DocumentQuery {
        cut: Utc.with_ymd_and_hms(2030, 1, 1, 0, 0, 0).unwrap(),
        known_by: None,
    };
    store
        .documents_before(&query)
        .expect("documents")
        .into_iter()
        .find(|d| d.available_at == instant("2024-03-04T15:00:00Z"))
        .expect("the second document")
}

#[test]
fn a_headline_of_novelty_exactly_075_is_not_stale() {
    // Cosine 1 / (2 * 2) = 0.25, so the novelty is 0.75.
    let store = headline_store("alpha epsilon zeta theta");

    derive(&store, &headline_config(), instant("2024-03-06T00:00:00Z")).expect("derive");

    assert_eq!(second_document(&store).stale, Some(false));
}

#[test]
fn a_headline_of_novelty_05_is_stale() {
    // Cosine 2 / 4 = 0.5, so the novelty is 0.5.
    let store = headline_store("alpha beta zeta theta");

    derive(&store, &headline_config(), instant("2024-03-06T00:00:00Z")).expect("derive");

    assert_eq!(second_document(&store).stale, Some(true));
}
