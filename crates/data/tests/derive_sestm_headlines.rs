//! R-997: `derive` stores `sestm_score` per stock and counting session as the mean score of its
//! single-stock headlines.
//! Digest items: S167-X01, S167-X15, S167-X06; sestm_score (text), text_model_before,
//! put_features, counting_session (calendar), documents_of (store).
//! The model is that of R-797: words `bad`, `good`, `o_plus = [0, 1]`, `o_minus = [1, 0]`.
//! With `lambda = 5` the score of `good` is 6/11 and that of `bad` is 5/11 (maximisers of
//! `6 ln p + 5 ln(1 - p)` and `5 ln p + 6 ln(1 - p)`), so their mean is 0.5.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::{derive, DeriveReport};
use pt_store::db::Store;
use pt_store::pit::{FeatureRow, NewRecord, NewTextModel, RecordKind};

/// The golden-section bracket is 1e-6 wide (architecture 6.8 "`sestm_score`, exact"), so each
/// score is within 5e-7 of its maximiser and so is their mean.
const TOLERANCE: f64 = 1e-6;

/// The model of R-797 as a body; the key names are those of `SestmModel`.
const BODY: &str = r#"{"words":["bad","good"],"o_plus":[0.0,1.0],"o_minus":[1.0,0.0]}"#;

fn config() -> Config {
    let universe = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"MSFT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[[stocks]]\nsymbol = \"MSFT\"\ncik = \"789019\"\nsic = 7372\n";
    parse(&format!("[tools]\nsestm_lambda = 5\n\n{universe}")).expect("config parses")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

/// A headline of `entity` tagged with `symbols`.
fn headline(entity: &str, symbols: &str, text: &str, at: &str) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: format!("{entity}-{symbols}-{text}-{at}"),
        entity: entity.to_string(),
        published_at: None,
        received_at: instant(at),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([
            ("text".to_string(), text.to_string()),
            ("symbols".to_string(), symbols.to_string()),
        ]),
    }
}

fn put_calendar(store: &Store) {
    let sessions: Vec<NaiveDate> = [
        "2024-02-28",
        "2024-02-29",
        "2024-03-01",
        "2024-03-04",
        "2024-03-05",
        "2024-03-06",
    ]
    .iter()
    .map(|d| d.parse().expect("date"))
    .collect();
    store.put_sessions(&sessions).expect("sessions");
}

fn put_model(store: &Store, fitted_through: &str, created_at: &str) {
    let stored = store
        .put_text_model(&NewTextModel {
            name: "sestm",
            version: 1,
            fitted_through: fitted_through.parse().expect("date"),
            params_json: "{}",
            body_json: BODY,
            n_articles: 10,
            created_at: instant(created_at),
        })
        .expect("model");
    assert!(stored);
}

/// A store with the calendar, the model fitted through 2024-02-29 at `model_created_at`, and
/// `rows`.
fn store_with(model_created_at: &str, rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    put_calendar(&store);
    put_model(&store, "2024-02-29", model_created_at);
    store.put_records(rows).expect("records");
    store
}

fn run(store: &Store) -> DeriveReport {
    derive(store, &config(), instant("2024-03-07T00:00:00Z")).expect("derive")
}

fn scores(store: &Store, symbol: &str) -> Vec<FeatureRow> {
    store
        .features_known(symbol, "sestm_score", None)
        .expect("features")
}

fn good_and_bad() -> Vec<NewRecord> {
    vec![
        headline("AAPL", "AAPL", "good", "2024-03-04T15:00:00Z"),
        headline("AAPL", "AAPL", "bad", "2024-03-04T16:00:00Z"),
    ]
}

#[test]
fn available_at_is_the_latest_headline_when_the_model_is_older() {
    let store = store_with("2024-03-01T00:00:00Z", &good_and_bad());

    run(&store);

    assert_eq!(
        scores(&store, "AAPL")[0].available_at,
        instant("2024-03-04T16:00:00Z")
    );
}

#[test]
fn available_at_is_the_model_creation_when_the_model_is_newer() {
    let store = store_with("2024-03-04T18:00:00Z", &good_and_bad());

    run(&store);

    assert_eq!(
        scores(&store, "AAPL")[0].available_at,
        instant("2024-03-04T18:00:00Z")
    );
}

#[test]
fn headline_tagged_with_two_symbols_is_not_used() {
    let mut rows = good_and_bad();
    rows.push(headline(
        "AAPL",
        "AAPL,MSFT",
        "good bad bad",
        "2024-03-04T17:00:00Z",
    ));
    let store = store_with("2024-03-01T00:00:00Z", &rows);

    run(&store);

    let stored = scores(&store, "AAPL");
    assert_eq!(stored.len(), 1);
    assert!(
        (stored[0].value - 0.5).abs() <= TOLERANCE,
        "{}",
        stored[0].value
    );
    assert_eq!(stored[0].available_at, instant("2024-03-04T16:00:00Z"));
}

#[test]
fn only_two_symbol_headlines_store_no_row_for_either_stock() {
    let store = store_with(
        "2024-03-01T00:00:00Z",
        &[headline(
            "AAPL",
            "AAPL,MSFT",
            "good",
            "2024-03-04T15:00:00Z",
        )],
    );

    let report = run(&store);

    assert!(scores(&store, "AAPL").is_empty());
    assert!(scores(&store, "MSFT").is_empty());
    assert_eq!(report.features, 0);
}

#[test]
fn duplicate_headline_is_not_used() {
    let mut rows = good_and_bad();
    rows.push(headline("AAPL", "AAPL", "good", "2024-03-04T17:00:00Z"));
    let store = store_with("2024-03-01T00:00:00Z", &rows);

    let report = run(&store);

    assert_eq!(report.duplicates, 1);
    let stored = scores(&store, "AAPL");
    assert_eq!(stored.len(), 1);
    assert!(
        (stored[0].value - 0.5).abs() <= TOLERANCE,
        "{}",
        stored[0].value
    );
    assert_eq!(stored[0].available_at, instant("2024-03-04T16:00:00Z"));
}

#[test]
fn headline_without_a_model_word_is_left_out_of_the_mean() {
    let mut rows = good_and_bad();
    rows.push(headline("AAPL", "AAPL", "zzz", "2024-03-04T17:00:00Z"));
    let store = store_with("2024-03-01T00:00:00Z", &rows);

    run(&store);

    let stored = scores(&store, "AAPL");
    assert_eq!(stored.len(), 1);
    assert!(
        (stored[0].value - 0.5).abs() <= TOLERANCE,
        "{}",
        stored[0].value
    );
}

#[test]
fn headlines_without_a_model_word_store_no_row() {
    let store = store_with(
        "2024-03-01T00:00:00Z",
        &[headline("AAPL", "AAPL", "zzz", "2024-03-04T15:00:00Z")],
    );

    let report = run(&store);

    assert!(scores(&store, "AAPL").is_empty());
    assert_eq!(report.features, 0);
}
