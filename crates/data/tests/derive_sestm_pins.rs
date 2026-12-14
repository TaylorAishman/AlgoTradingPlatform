//! R-999: `derive` hashes the model and every used headline into `inputs_sha256`, keeps a
//! headline without a model word in `available_at` and in that hash, reads the tags of `symbols`
//! trimmed and mapped by symbol or CIK, counts the content words of the stored text, and refuses
//! a stored model whose body is not the three lists (R-730 rules (c), (e), (h), (i), (j)).
//! Digest items: S167-X01, S167-X15, D-234, D-237.
//! The model is that of R-797: words `bad`, `good`, `o_plus = [0, 1]`, `o_minus = [1, 0]`.
//! The literal hashes are SHA-256 of `model=1` and the `text_sha256` lines of `good`, `bad`, `zzz`.
//! With `lambda = 5` the score of `good` is 6/11 and that of `bad` is 5/11, so their mean is 0.5.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use pt_config::config::{parse, Config};
use pt_data::derive::{derive, DeriveReport};
use pt_data::error::DataError;
use pt_store::db::Store;
use pt_store::pit::{FeatureRow, NewRecord, NewTextModel, RecordKind};

/// The golden-section bracket is 1e-6 wide (architecture 6.8 "`sestm_score`, exact"), so each
/// score is within 5e-7 of its maximiser and so is a mean of them.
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

/// A headline with the one field `text`.
fn untagged(entity: &str, text: &str, at: &str) -> NewRecord {
    let mut record = headline(entity, "", text, at);
    record.fields.remove("symbols");
    record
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

/// A store with the calendar, the model `body` (id 1) and `rows`.
fn store_with(body: &str, rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    put_calendar(&store);
    let stored = store
        .put_text_model(&NewTextModel {
            name: "sestm",
            version: 1,
            fitted_through: "2024-02-29".parse().expect("date"),
            params_json: "{}",
            body_json: body,
            n_articles: 10,
            created_at: instant("2024-03-01T00:00:00Z"),
        })
        .expect("model");
    assert!(stored);
    store.put_records(rows).expect("records");
    store
}

fn try_run(store: &Store) -> Result<DeriveReport, DataError> {
    derive(store, &config(), instant("2024-03-07T00:00:00Z"))
}

fn run(store: &Store) -> DeriveReport {
    try_run(store).expect("derive")
}

fn scores(store: &Store, symbol: &str) -> Vec<FeatureRow> {
    store
        .features_known(symbol, "sestm_score", None)
        .expect("features")
}

fn base() -> Vec<NewRecord> {
    vec![
        headline("AAPL", "AAPL", "good", "2024-03-04T15:00:00Z"),
        headline("AAPL", "AAPL", "bad", "2024-03-04T16:00:00Z"),
    ]
}

/// The one row of AAPL; its value is `expected` within the tolerance.
fn assert_one_aapl_row(store: &Store, expected: f64) {
    let rows = scores(store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert!(
        (rows[0].value - expected).abs() <= TOLERANCE,
        "{}",
        rows[0].value
    );
}

#[test]
fn inputs_hash_covers_model_id_and_headline_hashes_in_read_order() {
    let store = store_with(BODY, &base());

    run(&store);

    let rows = scores(&store, "AAPL");
    assert_eq!(rows.len(), 1);
    assert_eq!(
        rows[0].inputs_sha256,
        "82da1dedc91c3ee09ff51e4192bacee6ceda8f11b752f39d040a0d0ac3910048"
    );
}

#[test]
fn inputs_hash_is_the_same_for_the_reversed_put_order() {
    let mut rows = base();
    rows.reverse();
    let store = store_with(BODY, &rows);

    run(&store);

    let stored = scores(&store, "AAPL");
    assert_eq!(stored.len(), 1);
    assert_eq!(
        stored[0].inputs_sha256,
        "82da1dedc91c3ee09ff51e4192bacee6ceda8f11b752f39d040a0d0ac3910048"
    );
}

#[test]
fn headline_without_a_model_word_counts_in_available_at_and_hash_not_in_value() {
    let mut rows = base();
    rows.push(headline("AAPL", "AAPL", "zzz", "2024-03-04T17:00:00Z"));
    let store = store_with(BODY, &rows);

    run(&store);

    assert_one_aapl_row(&store, 0.5);
    let stored = scores(&store, "AAPL");
    assert_eq!(stored[0].available_at, instant("2024-03-04T17:00:00Z"));
    assert_eq!(
        stored[0].inputs_sha256,
        "b2eece95a58baf4cb8033c008105b129ded1150559086fccdbf80fd58baea21b"
    );
}

#[test]
fn tags_are_trimmed_deduplicated_and_mapped_by_symbol_or_cik() {
    let tagged = [" AAPL , XYZ ", "AAPL,AAPL", "0000320193"];
    for symbols in tagged {
        let store = store_with(
            BODY,
            &[headline("AAPL", symbols, "good", "2024-03-04T15:00:00Z")],
        );

        run(&store);

        assert_one_aapl_row(&store, 6.0 / 11.0);
    }
}

#[test]
fn headline_is_scored_for_the_stock_of_its_tag_not_its_entity() {
    let store = store_with(
        BODY,
        &[headline("MSFT", "AAPL", "good", "2024-03-04T15:00:00Z")],
    );

    run(&store);

    assert_one_aapl_row(&store, 6.0 / 11.0);
    assert!(scores(&store, "MSFT").is_empty());
}

#[test]
fn headline_with_two_stocks_unknown_case_empty_text_or_no_symbols_is_not_used() {
    let unused = [
        headline("AAPL", "AAPL,0000789019", "good", "2024-03-04T15:00:00Z"),
        headline("AAPL", "aapl", "good", "2024-03-04T15:00:00Z"),
        headline("AAPL", "", "good", "2024-03-04T15:00:00Z"),
        untagged("AAPL", "good", "2024-03-04T15:00:00Z"),
    ];
    for record in unused {
        let store = store_with(BODY, &[record]);

        let report = run(&store);

        assert!(scores(&store, "AAPL").is_empty());
        assert!(scores(&store, "MSFT").is_empty());
        assert_eq!(report.features, 0);
    }
}

#[test]
fn words_are_counted_as_content_words_of_the_stored_text() {
    let store = store_with(
        BODY,
        &[headline(
            "AAPL",
            "AAPL",
            "The GOOD, good!",
            "2024-03-04T15:00:00Z",
        )],
    );

    run(&store);

    assert_one_aapl_row(&store, 6.0 / 11.0);
}

#[test]
fn body_with_an_extra_key_and_integer_numbers_is_read() {
    let body = r#"{"words":["bad","good"],"o_plus":[0,1],"o_minus":[1,0],"note":"x"}"#;
    let store = store_with(body, &base());

    run(&store);

    assert_one_aapl_row(&store, 0.5);
}

#[test]
fn body_that_is_not_the_three_lists_is_invalid_and_stores_no_row() {
    let bodies = [
        "{}",
        "not json",
        r#"{"words":["bad","good"],"o_plus":[0.0],"o_minus":[1.0,0.0]}"#,
        r#"{"words":["bad","good"],"o_plus":[0.0,"x"],"o_minus":[1.0,0.0]}"#,
        r#"{"words":["bad",1],"o_plus":[0.0,1.0],"o_minus":[1.0,0.0]}"#,
    ];
    for body in bodies {
        let store = store_with(body, &base());

        let result = try_run(&store);

        assert!(
            matches!(result, Err(DataError::Invalid(_))),
            "{body}: {result:?}"
        );
        assert!(scores(&store, "AAPL").is_empty(), "{body}");
    }
}

#[test]
fn empty_body_is_not_read_when_there_is_no_headline() {
    let store = store_with("{}", &[]);

    let report = run(&store);

    assert_eq!(report.features, 0);
}
