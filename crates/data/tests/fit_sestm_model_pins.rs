//! R-1002: `fit_sestm_if_due` stores a model of `version` 1 with `params_json` `{}` and `created_at` `now`, fits
//! again in a later month on the articles closed by then, and judges the month on the latest model fitted
//! through the session or earlier.
//! Digest items: D-324, D-151; sestm_fit, put_text_model, text_model_before.
//! Test-only: every case passes on the code of G52.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_data::derive::derive;
use pt_data::sestm_fit::fit_sestm_if_due;
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::pit::{NewRecord, NewTextModel, RecordKind, TextModelRow};
use rust_decimal::Decimal;

/// Sessions 0 to 13 carry bars; the eight after them only extend the calendar.
const SESSIONS: [&str; 21] = [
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
    "2024-03-26",
    "2024-03-27",
    "2024-03-28",
    "2024-04-01",
    "2024-04-02",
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

/// A store with the calendar (unless `calendar` is false), the bars and the documents of `articles` (derive has run).
fn store_with(articles: &[NewRecord], calendar: bool) -> Store {
    let store = Store::open_in_memory().expect("store");
    if calendar {
        let sessions: Vec<NaiveDate> = SESSIONS.iter().map(|s| date(s)).collect();
        store.put_sessions(&sessions).expect("sessions");
    }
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

fn fit_at(store: &Store, session: &str, now: &str) -> bool {
    fit_sestm_if_due(store, &config(10), date(session), instant(now)).expect("fit")
}

fn fit(store: &Store, session: &str) -> bool {
    fit_at(store, session, "2024-03-22T00:00:00Z")
}

/// A model put by hand: the SESTM fixture model fitted through `through`.
fn put_by_hand(store: &Store, through: &str) {
    store
        .put_text_model(&NewTextModel {
            name: "sestm",
            version: 1,
            fitted_through: date(through),
            params_json: "{}",
            body_json: r#"{"words":["bad","good"],"o_plus":[0.0,1.0],"o_minus":[1.0,0.0]}"#,
            n_articles: 10,
            created_at: instant("2024-03-01T00:00:00Z"),
        })
        .expect("put model");
}

/// R-1002 (1): the stored row.
#[test]
fn stored_model_has_version_one_empty_params_and_created_at_now() {
    let store = store_with(&ten(), true);

    assert!(fit_at(&store, FIT_SESSION, "2024-03-22T01:02:03Z"));

    let row = model(&store).expect("model");
    assert_eq!(row.id, 1);
    assert_eq!(row.name, "sestm");
    assert_eq!(row.version, 1);
    assert_eq!(row.fitted_through, date("2024-03-21"));
    assert_eq!(row.params_json, "{}");
    assert_eq!(row.n_articles, 10);
    assert_eq!(row.created_at, instant("2024-03-22T01:02:03Z"));
    let body: serde_json::Value = serde_json::from_str(&row.body_json).expect("body is JSON");
    let keys: Vec<&str> = body
        .as_object()
        .expect("body is an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(keys, vec!["o_minus", "o_plus", "words"]);
}

/// R-1002 (2): a later month fits again on the articles closed by then.
#[test]
fn later_month_fits_again_on_the_articles_closed_by_then() {
    let rows: Vec<NewRecord> = (0..=10).map(|i| article(i, texts(i))).collect();
    let store = store_with(&rows, true);
    assert!(fit(&store, FIT_SESSION));

    assert!(fit_at(&store, "2024-04-01", "2024-04-02T00:00:00Z"));

    let row = model(&store).expect("model");
    assert_eq!(row.fitted_through, date("2024-04-01"));
    assert_eq!(row.n_articles, 11);
    assert_eq!(row.version, 1);
    assert_eq!(row.created_at, instant("2024-04-02T00:00:00Z"));
    let earlier = store
        .text_model_before("sestm", date("2024-04-01"), None)
        .expect("earlier")
        .expect("earlier model");
    assert_eq!(earlier.fitted_through, date("2024-03-21"));
    assert_eq!(earlier.n_articles, 10);
    assert!(!fit_at(&store, "2024-04-01", "2024-04-02T00:00:00Z"));
    assert!(!fit_at(&store, "2024-04-02", "2024-04-02T00:00:00Z"));
    assert_eq!(model(&store), Some(row));
}

/// R-1002 (3): a model fitted after the session is not the latest through the session.
#[test]
fn model_fitted_after_the_session_does_not_block_the_fit() {
    let store = store_with(&ten(), true);
    put_by_hand(&store, "2024-03-25");

    assert!(fit(&store, FIT_SESSION));

    let row = store
        .text_model_before("sestm", date("2024-03-22"), None)
        .expect("model")
        .expect("model");
    assert_eq!(row.fitted_through, date("2024-03-21"));
}

/// R-1002 (4): the month is judged on the latest model fitted through the session or earlier.
#[test]
fn month_is_judged_on_the_latest_model_fitted_through_the_session() {
    let store = store_with(&ten(), true);
    put_by_hand(&store, "2024-03-05");
    let by_hand = model(&store).expect("model");
    assert!(!fit(&store, FIT_SESSION));
    assert_eq!(model(&store), Some(by_hand));

    let cases = [
        ("2024-03-21", false),
        ("2024-02-29", true),
        ("2023-03-21", true),
    ];
    for (through, due) in cases {
        let store = store_with(&ten(), true);
        put_by_hand(&store, through);
        assert_eq!(fit(&store, FIT_SESSION), due, "model through {through}");
    }
}

/// R-1002 (5): no stored session.
#[test]
fn store_without_a_calendar_returns_false_and_stores_no_model() {
    let store = store_with(&ten(), false);

    assert!(!fit(&store, FIT_SESSION));

    assert_eq!(model(&store), None);
}

/// R-1002 (6): too early a session.
#[test]
fn session_without_an_article_before_the_cut_or_a_second_session_returns_false() {
    let store = store_with(&ten(), true);

    assert!(!fit(&store, "2024-03-07"));
    assert_eq!(model(&store), None);
    assert!(!fit(&store, "2024-03-05"));
    assert_eq!(model(&store), None);
}
