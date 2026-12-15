//! R-1000 (cases (1) to (6), of R-731): `fit_sestm_if_due` fits on articles whose label window has closed, once per month,
//! when enough exist, on the tokenisation `derive` scores on.
//! Digest items: S167-X04, S167-X06, D-151; sestm_fit (text), put_text_model, documents_of,
//! bars_asof (store), content_words, term_counts (text).
//! The ten articles are those of R-796 and R-797: article i has its counting session on the
//! session `i + 2` of the calendar, `y` 0.01 to 0.05 for the five `good` ones and -0.01 to
//! -0.05 for the five `bad` ones, and the closes of sessions `i` and `i + 3` give that `y`.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_data::derive::derive;
use pt_data::sestm_fit::fit_sestm_if_due;
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::pit::{NewRecord, RecordKind, TextModelRow};
use rust_decimal::Decimal;

/// The score of `good` is 6/11 with `lambda = 5`, within 5e-7 (R-730), so 1e-6 here.
const SCORE_TOLERANCE: f64 = 1e-6;

/// Sessions 0 to 13 carry bars; the two after them only extend the calendar.
const SESSIONS: [&str; 16] = [
    "2024-03-04",
    "2024-03-05",
    "2024-03-06",
    "2024-03-07",
    "2024-03-08",
    "2024-03-11",
    "2024-03-12",
    "2024-03-13",
    "2024-03-14",
    "2024-03-15",
    "2024-03-18",
    "2024-03-19",
    "2024-03-20",
    "2024-03-21",
    "2024-03-22",
    "2024-03-25",
];
/// Two sessions after the counting session of the last of the ten articles (session 11).
const FIT_SESSION: &str = "2024-03-21";

fn date(text: &str) -> NaiveDate {
    text.parse().expect("date")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn config(min_articles: u32) -> Config {
    let text = format!(
        "[tools]\nsestm_lambda = 5\nsestm_words_per_side = 1\nsestm_kappa_quantile = 0\n\
sestm_min_articles = {min_articles}\n\n\
[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n"
    );
    parse(&text).expect("config parses")
}

/// The label of article `i`; article 10 is the extra one of the left-out case.
fn label(i: usize) -> Decimal {
    match i {
        0..=4 => Decimal::new(i as i64 + 1, 2),
        5..=9 => -Decimal::new(i as i64 - 4, 2),
        _ => Decimal::new(2, 2),
    }
}

/// The close of session `i`: `c(i + 3) = c(i) * (1 + y_i)`, so `c(t + 1) / c(t - 2) - 1 = y`.
fn close(i: usize) -> Decimal {
    if i < 3 {
        Decimal::from(100)
    } else {
        close(i - 3) * (Decimal::ONE + label(i - 3))
    }
}

fn bar_rows(adjustment: Adjustment) -> Vec<BarRow> {
    (0..14)
        .map(|i| {
            let price = Price::new(close(i)).expect("price");
            BarRow {
                bar: Bar {
                    symbol: Symbol::new("AAPL").expect("symbol"),
                    date: date(SESSIONS[i]),
                    open: price,
                    high: price,
                    low: price,
                    close: price,
                    volume: 1000,
                },
                adjustment,
                feed: "sip".to_string(),
            }
        })
        .collect()
}

fn headline(text: &str, at: &str) -> NewRecord {
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: format!("{text}-{at}"),
        entity: "AAPL".to_string(),
        published_at: None,
        received_at: instant(at),
        payload_sha256: "p".repeat(64),
        fields: BTreeMap::from([
            ("text".to_string(), text.to_string()),
            ("symbols".to_string(), "AAPL".to_string()),
        ]),
    }
}

/// Article `i` as a headline at 15:00Z on its counting session.
fn article(i: usize, text: &str) -> NewRecord {
    headline(text, &format!("{}T15:00:00Z", SESSIONS[i + 2]))
}

fn texts(i: usize) -> &'static str {
    if i < 5 || i == 10 {
        "good good neutral"
    } else {
        "bad bad neutral"
    }
}

/// A store with the calendar, the bars and the documents of `articles` (derive has run).
fn store_with(articles: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    let sessions: Vec<NaiveDate> = SESSIONS.iter().map(|s| date(s)).collect();
    store.put_sessions(&sessions).expect("sessions");
    for adjustment in [Adjustment::Raw, Adjustment::All] {
        store
            .upsert_bars(&bar_rows(adjustment), instant("2024-03-01T00:00:00Z"))
            .expect("bars");
    }
    store.put_records(articles).expect("records");
    derive(&store, &config(10), instant("2024-03-22T00:00:00Z")).expect("derive");
    store
}

fn ten() -> Vec<NewRecord> {
    (0..10).map(|i| article(i, texts(i))).collect()
}

fn model(store: &Store) -> Option<TextModelRow> {
    store
        .text_model_before("sestm", date("2030-01-01"), None)
        .expect("model")
}

fn fit(store: &Store, min: u32, session: &str) -> bool {
    fit_sestm_if_due(
        store,
        &config(min),
        date(session),
        instant("2024-03-22T00:00:00Z"),
    )
    .expect("fit")
}

#[test]
fn second_call_in_the_same_month_returns_false_and_stores_nothing_new() {
    let store = store_with(&ten());
    assert!(fit(&store, 10, FIT_SESSION));
    let first = model(&store).expect("model");

    assert!(!fit(&store, 10, FIT_SESSION));
    assert!(!fit(&store, 10, "2024-03-22"));

    assert_eq!(model(&store), Some(first));
}

#[test]
fn fewer_articles_than_the_minimum_returns_false_and_stores_nothing() {
    let store = store_with(&ten());

    assert!(!fit(&store, 11, FIT_SESSION));

    assert_eq!(model(&store), None);
}

#[test]
fn no_article_returns_false_and_stores_nothing() {
    let store = store_with(&[]);

    assert!(!fit(&store, 10, FIT_SESSION));

    assert_eq!(model(&store), None);
}

#[test]
fn article_whose_next_session_is_the_fit_session_is_left_out() {
    // Article 10 has t = session 12, so t + 1 is the fit session (session 13).
    let mut rows = ten();
    rows.push(article(10, texts(10)));
    let store = store_with(&rows);

    assert!(fit(&store, 10, FIT_SESSION));

    assert_eq!(model(&store).expect("model").n_articles, 10);
}

#[test]
fn fit_that_fails_with_too_few_articles_returns_false_and_stores_nothing() {
    // Every article holds only `neutral` (f = 1/2): no word is selected, so the fit refuses.
    let rows: Vec<NewRecord> = (0..10).map(|i| article(i, "neutral")).collect();
    let store = store_with(&rows);

    assert!(!fit(&store, 10, FIT_SESSION));

    assert_eq!(model(&store), None);
}

#[test]
fn stored_model_is_read_by_derive_to_score_a_later_headline() {
    let mut rows = ten();
    rows.push(headline("good", "2024-03-22T15:00:00Z"));
    let store = store_with(&rows);
    assert!(fit(&store, 10, FIT_SESSION));

    derive(&store, &config(10), instant("2024-03-26T00:00:00Z")).expect("derive");

    let scores = store
        .features_known("AAPL", "sestm_score", None)
        .expect("features");
    assert_eq!(scores.len(), 1);
    assert_eq!(scores[0].period, "2024-03-22");
    assert!(
        (scores[0].value - 6.0 / 11.0).abs() <= SCORE_TOLERANCE,
        "{}",
        scores[0].value
    );
}
