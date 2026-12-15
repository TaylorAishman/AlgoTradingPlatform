//! R-1001: `fit_sestm_if_due` labels an article with the `Adjustment::All` closes of
//! `data.feed` of the one stock its headline is tagged with, and leaves out an article that
//! lacks a close on `t-2` or on `t+1`.
//! Digest items: S167-X04, D-324 (card research-text-signals); fit fixture of R-731.
//! Per Revision 18 A4 no case asserts a `features` count.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use pt_config::config::{parse, Config};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_data::derive::derive;
use pt_data::sestm_fit::fit_sestm_if_due;
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::pit::{NewRecord, RecordKind};
use rust_decimal::Decimal;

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
/// `S13`, the session of every fit.
const FIT_SESSION: &str = "2024-03-21";
const NOW: &str = "2024-03-22T00:00:00Z";

fn date(text: &str) -> NaiveDate {
    text.parse().expect("date")
}

fn instant(text: &str) -> DateTime<Utc> {
    text.parse().expect("instant")
}

fn config() -> Config {
    let text = "[tools]\nsestm_lambda = 5\nsestm_words_per_side = 1\nsestm_kappa_quantile = 0\n\
sestm_min_articles = 10\n\n\
[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"MSFT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[[stocks]]\nsymbol = \"MSFT\"\ncik = \"789019\"\nsic = 7372\n";
    parse(text).expect("config parses")
}

fn label(i: usize) -> Decimal {
    match i {
        0..=4 => Decimal::new(i as i64 + 1, 2),
        _ => -Decimal::new(i as i64 - 4, 2),
    }
}

/// The AAPL close of session `i`, so that `c(t+1) / c(t-2) - 1` is the label of article `i`.
fn aapl_close(i: usize) -> Decimal {
    if i < 3 {
        Decimal::from(100)
    } else {
        aapl_close(i - 3) * (Decimal::ONE + label(i - 3))
    }
}

fn msft_close(i: usize) -> Decimal {
    Decimal::from(if i < 3 { 100 } else { 106 })
}

/// One bar per session `S0` to `S13` of `symbol`, except the sessions in `skip`.
fn bars(
    symbol: &str,
    close: fn(usize) -> Decimal,
    adjustment: Adjustment,
    feed: &str,
    skip: &[usize],
) -> Vec<BarRow> {
    (0..14)
        .filter(|i| !skip.contains(i))
        .map(|i| {
            let price = Price::new(close(i)).expect("price");
            BarRow {
                bar: Bar {
                    symbol: Symbol::new(symbol).expect("symbol"),
                    date: date(SESSIONS[i]),
                    open: price,
                    high: price,
                    low: price,
                    close: price,
                    volume: 1000,
                },
                adjustment,
                feed: feed.to_string(),
            }
        })
        .collect()
}

fn aapl_bars(adjustment: Adjustment, feed: &str) -> Vec<BarRow> {
    bars("AAPL", aapl_close, adjustment, feed, &[])
}

fn msft_bars(skip: &[usize]) -> Vec<BarRow> {
    [Adjustment::Raw, Adjustment::All]
        .into_iter()
        .flat_map(|adjustment| bars("MSFT", msft_close, adjustment, "sip", skip))
        .collect()
}

fn headline(entity: &str, symbols: Option<&str>, text: &str, at: &str) -> NewRecord {
    let mut fields = BTreeMap::from([("text".to_string(), text.to_string())]);
    fields.extend(symbols.map(|s| ("symbols".to_string(), s.to_string())));
    NewRecord {
        source: "wire".to_string(),
        kind: RecordKind::Headline,
        external_id: format!("{entity}-{text}-{at}"),
        entity: entity.to_string(),
        published_at: None,
        received_at: instant(at),
        payload_sha256: "p".repeat(64),
        fields,
    }
}

fn ten() -> Vec<NewRecord> {
    (0..10)
        .map(|i| {
            let text = if i < 5 {
                "good good neutral"
            } else {
                "bad bad neutral"
            };
            headline(
                "AAPL",
                Some("AAPL"),
                text,
                &format!("{}T15:00:00Z", SESSIONS[i + 2]),
            )
        })
        .collect()
}

/// The headline `X`: its `t` is `S2`.
fn x() -> NewRecord {
    headline(
        "MSFT",
        Some("MSFT"),
        "good good neutral",
        "2024-03-06T16:00:00Z",
    )
}

/// A store with the sessions, `bar_rows`, `records`, and one `derive`.
fn store_with(bar_rows: &[BarRow], records: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().expect("store");
    let sessions: Vec<NaiveDate> = SESSIONS.iter().map(|s| date(s)).collect();
    store.put_sessions(&sessions).expect("sessions");
    store
        .upsert_bars(bar_rows, instant("2024-03-01T00:00:00Z"))
        .expect("bars");
    store.put_records(records).expect("records");
    derive(&store, &config(), instant(NOW)).expect("derive");
    store
}

/// The fit of `S13`: its result and the `n_articles` of the stored model, if any.
fn fit_outcome(store: &Store, cfg: &Config) -> (bool, Option<u32>) {
    let fitted =
        fit_sestm_if_due(store, cfg, date(FIT_SESSION), instant(NOW)).expect("fit returns Ok");
    let model = store
        .text_model_before("sestm", date("2030-01-01"), None)
        .expect("model lookup");
    (fitted, model.map(|row| row.n_articles))
}

fn with_x(msft: &[BarRow]) -> Store {
    let rows = [aapl_bars(Adjustment::All, "sip"), msft.to_vec()].concat();
    store_with(&rows, &[ten(), vec![x()]].concat())
}

#[test]
fn all_adjustment_bars_alone_fit_ten_articles() {
    // R-1001 (1).
    let store = store_with(&aapl_bars(Adjustment::All, "sip"), &ten());
    assert_eq!(fit_outcome(&store, &config()), (true, Some(10)));
}

#[test]
fn raw_adjustment_bars_alone_leave_every_article_out() {
    // R-1001 (1), negative.
    let store = store_with(&aapl_bars(Adjustment::Raw, "sip"), &ten());
    assert_eq!(fit_outcome(&store, &config()), (false, None));
}

#[test]
fn iex_only_bars_do_not_label_under_the_sip_feed() {
    // R-1001 (2), negative.
    let rows = [
        aapl_bars(Adjustment::Raw, "iex"),
        aapl_bars(Adjustment::All, "iex"),
    ]
    .concat();
    let store = store_with(&rows, &ten());
    assert_eq!(fit_outcome(&store, &config()), (false, None));
}

#[test]
fn iex_only_bars_label_when_data_feed_is_iex() {
    // R-1001 (2).
    let rows = [
        aapl_bars(Adjustment::Raw, "iex"),
        aapl_bars(Adjustment::All, "iex"),
    ]
    .concat();
    let store = store_with(&rows, &ten());
    let mut cfg = config();
    cfg.data.feed = "iex".to_string();
    assert_eq!(fit_outcome(&store, &cfg), (true, Some(10)));
}

#[test]
fn headline_of_a_second_stock_is_labelled_by_its_own_closes() {
    // R-1001 (3).
    let store = with_x(&msft_bars(&[]));
    assert_eq!(fit_outcome(&store, &config()), (true, Some(11)));
}

#[test]
fn missing_close_on_t_minus_2_leaves_the_article_out() {
    // R-1001 (3), edge: the first close of the window missing.
    let store = with_x(&msft_bars(&[0]));
    assert_eq!(fit_outcome(&store, &config()), (true, Some(10)));
}

#[test]
fn missing_close_on_t_plus_1_leaves_the_article_out() {
    // R-1001 (4), edge: the last close of the window missing.
    let store = with_x(&msft_bars(&[3]));
    assert_eq!(fit_outcome(&store, &config()), (true, Some(10)));
}

#[test]
fn stock_without_bars_leaves_its_article_out_and_the_fit_goes_on() {
    // R-1001 (4): an article left out does not stop the fit.
    let store = with_x(&[]);
    assert_eq!(fit_outcome(&store, &config()), (true, Some(10)));
}

fn eleventh(symbols: Option<&str>) -> Store {
    let extra = headline("MSFT", symbols, "good good neutral", "2024-03-06T16:00:00Z");
    store_with(
        &aapl_bars(Adjustment::All, "sip"),
        &[ten(), vec![extra]].concat(),
    )
}

#[test]
fn aapl_tag_labels_by_the_aapl_closes_whatever_the_entity() {
    // R-1001 (5): the entity is not read.
    let store = eleventh(Some("AAPL"));
    assert_eq!(fit_outcome(&store, &config()), (true, Some(11)));
}

#[test]
fn cik_tag_labels_by_the_closes_of_its_stock() {
    // R-1001 (5): a CIK tag.
    let store = eleventh(Some("0000320193"));
    assert_eq!(fit_outcome(&store, &config()), (true, Some(11)));
}

#[test]
fn headline_tagged_with_two_stocks_is_no_article() {
    // R-1001 (5), negative.
    let store = eleventh(Some("AAPL,MSFT"));
    assert_eq!(fit_outcome(&store, &config()), (true, Some(10)));
}

#[test]
fn headline_without_a_symbols_field_is_no_article() {
    // R-1001 (5), negative.
    let store = eleventh(None);
    assert_eq!(fit_outcome(&store, &config()), (true, Some(10)));
}
