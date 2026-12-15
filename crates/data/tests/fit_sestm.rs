//! R-731: `fit_sestm_if_due` fits on articles whose label window has closed, once per month,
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

/// The `o_plus` and `o_minus` of R-797 are asserted within 1e-12 (R-797 revision 5).
const TOLERANCE: f64 = 1e-12;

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

fn floats(value: &serde_json::Value, key: &str) -> Vec<f64> {
    value[key]
        .as_array()
        .expect("list")
        .iter()
        .map(|v| v.as_f64().expect("number"))
        .collect()
}

#[test]
fn ten_closed_articles_fit_and_store_the_model_of_r797() {
    let store = store_with(&ten());

    assert!(fit(&store, 10, FIT_SESSION));

    let row = model(&store).expect("model stored");
    assert_eq!(row.name, "sestm");
    assert_eq!(row.fitted_through, date(FIT_SESSION));
    assert_eq!(row.n_articles, 10);
    let body: serde_json::Value = serde_json::from_str(&row.body_json).expect("json body");
    assert_eq!(body["words"], serde_json::json!(["bad", "good"]));
    for (key, want) in [("o_plus", [0.0, 1.0]), ("o_minus", [1.0, 0.0])] {
        let got = floats(&body, key);
        assert_eq!(got.len(), 2, "{key}");
        assert!(
            got.iter()
                .zip(want)
                .all(|(g, w)| (g - w).abs() <= TOLERANCE),
            "{key}: {got:?}"
        );
    }
}
