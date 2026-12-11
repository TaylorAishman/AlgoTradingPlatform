//! R-725: the store-backed view serves adjusted bars and features as of the load instant,
//! with `adj_closes`, `exec_bar` and `adv_shares` unchanged. Digest items: G54 (AdjBar, features_known, bars_asof).

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, PriceBasis, Symbol};
use pt_core::view::{FeatureName, HistoryView, MarketView};
use pt_data::view::StoreView;
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::pit::NewFeature;
use rust_decimal::Decimal;

// Exact decimals are converted to f64 once; the converted values are compared within 1e-9.
const TOL: f64 = 1e-9;

fn spy() -> Symbol {
    Symbol::new("SPY").unwrap()
}

fn aapl() -> Symbol {
    Symbol::new("AAPL").unwrap()
}

fn gpa() -> FeatureName {
    FeatureName::new("gpa").unwrap()
}

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 1, d).unwrap()
}

fn at(month: u32, d: u32, h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, month, d, h, 0, 0).unwrap()
}

fn t1() -> DateTime<Utc> {
    at(2, 1, 12)
}

fn t2() -> DateTime<Utc> {
    at(3, 1, 12)
}

fn t3() -> DateTime<Utc> {
    at(4, 1, 12)
}

fn price(v: i64) -> Price {
    Price::new(Decimal::new(v, 0)).unwrap()
}

/// A bar whose open, high, low, close differ: close `c`, open `c - 2`, high `c + 1`, low `c - 3`.
fn row(date: NaiveDate, c: i64, volume: u64) -> BarRow {
    BarRow {
        bar: Bar {
            symbol: spy(),
            date,
            open: price(c - 2),
            high: price(c + 1),
            low: price(c - 3),
            close: price(c),
            volume,
        },
        adjustment: Adjustment::All,
        feed: "iex".to_string(),
    }
}

/// Jan 2, 3, 4 at t1 with closes 100, 101, 102 and volumes 1000, 2000, 3000; Jan 3 again at t2 with close 150.
fn bar_store() -> Store {
    let store = Store::open_in_memory().unwrap();
    let first = [
        row(day(2), 100, 1000),
        row(day(3), 101, 2000),
        row(day(4), 102, 3000),
    ];
    store.upsert_bars(&first, t1()).unwrap();
    store.upsert_bars(&[row(day(3), 150, 2500)], t2()).unwrap();
    store
}

fn load(store: &Store, symbols: &[Symbol], asof: Option<DateTime<Utc>>) -> StoreView {
    StoreView::load(store, symbols, "iex", PriceBasis::Adjusted, asof).unwrap()
}

fn assert_bar(bar: &pt_core::view::AdjBar, date: NaiveDate, c: f64, volume: f64) {
    assert_eq!(bar.date, date);
    assert!((bar.open - (c - 2.0)).abs() < TOL, "open {}", bar.open);
    assert!((bar.high - (c + 1.0)).abs() < TOL, "high {}", bar.high);
    assert!((bar.low - (c - 3.0)).abs() < TOL, "low {}", bar.low);
    assert!((bar.close - c).abs() < TOL, "close {}", bar.close);
    assert!((bar.volume - volume).abs() < TOL, "volume {}", bar.volume);
}

fn closes(bars: &[pt_core::view::AdjBar]) -> Vec<f64> {
    bars.iter().map(|b| b.close).collect()
}

fn assert_close_list(got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() < TOL, "got {g}, want {w}");
    }
}

fn feature_row<'a>(
    period: &'a str,
    value: f64,
    available_at: DateTime<Utc>,
    computed_at: DateTime<Utc>,
    hash: &'a str,
) -> NewFeature<'a> {
    NewFeature {
        entity: "AAPL",
        name: "gpa",
        version: 1,
        period,
        value,
        available_at,
        computed_at,
        inputs_sha256: hash,
    }
}

/// (AAPL, gpa): the row of 2023-09-30 available 2023-11-03 computed at t1; the row of 2023-12-31
/// available 2024-02-10 computed at t3.
fn feature_store() -> Store {
    let store = Store::open_in_memory().unwrap();
    let rows = [
        feature_row("2023-09-30", 0.2, at(1, 2, 10), t1(), "h1"),
        feature_row("2023-12-31", 0.3, at(2, 10, 10), t3(), "h3"),
    ];
    store.put_features(&rows).unwrap();
    store
}

// R-725: with asof None the restated version of a date is served, with every field.
#[test]
fn adj_bars_without_instant_serve_the_latest_version_with_all_fields() {
    let view = load(&bar_store(), &[spy()], None);
    let got = view.adj_bars(&spy(), day(4), 10);
    assert_eq!(got.len(), 3);
    assert_bar(&got[0], day(2), 100.0, 1000.0);
    assert_bar(&got[1], day(3), 150.0, 2500.0);
    assert_bar(&got[2], day(4), 102.0, 3000.0);
}

// R-725: with asof t1 the t1 version is served.
#[test]
fn adj_bars_as_of_t1_serve_the_t1_version() {
    let view = load(&bar_store(), &[spy()], Some(t1()));
    let got = view.adj_bars(&spy(), day(4), 10);
    assert_eq!(got.len(), 3);
    assert_bar(&got[1], day(3), 101.0, 2000.0);
}

// R-725: the closes of adj_bars equal adj_closes, with and without an instant.
#[test]
fn adj_bar_closes_equal_adj_closes_in_both_loads() {
    let store = bar_store();
    for asof in [None, Some(t1())] {
        let view = load(&store, &[spy()], asof);
        let bars = view.adj_bars(&spy(), day(4), 10);
        let adj = view.adj_closes(&spy(), day(4), 10);
        assert_eq!(
            bars.iter().map(|b| b.date).collect::<Vec<_>>(),
            adj.iter().map(|(d, _)| *d).collect::<Vec<_>>()
        );
        let adj_values: Vec<f64> = adj.iter().map(|(_, c)| *c).collect();
        assert_close_list(&closes(&bars), &adj_values);
    }
}

// R-725 edge: asof to the second; a version fetched exactly at asof is included, one second earlier is not.
#[test]
fn adj_bars_asof_is_inclusive_to_the_second() {
    let store = bar_store();
    let at_t2 = load(&store, &[spy()], Some(t2()));
    assert_close_list(
        &closes(&at_t2.adj_bars(&spy(), day(4), 10)),
        &[100.0, 150.0, 102.0],
    );
    let before_t2 = load(&store, &[spy()], Some(t2() - chrono::Duration::seconds(1)));
    assert_close_list(
        &closes(&before_t2.adj_bars(&spy(), day(4), 10)),
        &[100.0, 101.0, 102.0],
    );
}

// R-725 edge: oldest first, on or before asof, at most max.
#[test]
fn adj_bars_are_oldest_first_bounded_by_asof_and_max() {
    let view = load(&bar_store(), &[spy()], None);
    let upto = view.adj_bars(&spy(), day(3), 10);
    assert_eq!(
        upto.iter().map(|b| b.date).collect::<Vec<_>>(),
        vec![day(2), day(3)]
    );
    let last_two = view.adj_bars(&spy(), day(4), 2);
    assert_eq!(
        last_two.iter().map(|b| b.date).collect::<Vec<_>>(),
        vec![day(3), day(4)]
    );
}

// R-725 edge: max above the count returns every bar; before any data and unknown symbol are empty.
#[test]
fn adj_bars_max_above_count_and_missing_symbol_or_date() {
    let view = load(&bar_store(), &[spy()], None);
    assert_eq!(view.adj_bars(&spy(), day(4), 1000).len(), 3);
    assert!(view.adj_bars(&spy(), day(1), 10).is_empty());
    assert!(view.adj_bars(&aapl(), day(4), 10).is_empty());
}

// R-725: exec_bar and adv_shares are unchanged, as of the instant.
#[test]
fn exec_bar_and_adv_shares_stay_as_of_the_load_instant() {
    let store = bar_store();
    let old = load(&store, &[spy()], Some(t1()));
    let new = load(&store, &[spy()], None);
    let old_bar = old.exec_bar(&spy(), day(3)).unwrap();
    assert_eq!(old_bar.close, price(101));
    assert_eq!(old_bar.volume, 2000);
    assert_eq!(new.exec_bar(&spy(), day(3)).unwrap().close, price(150));
    let old_adv = old.adv_shares(&spy(), day(4), 3).unwrap();
    assert!((old_adv - 2000.0).abs() < TOL);
    let new_adv = new.adv_shares(&spy(), day(4), 3).unwrap();
    assert!((new_adv - 6500.0 / 3.0).abs() < TOL);
    assert!(new.adv_shares(&spy(), day(4), 4).is_none());
}

// R-725: asof t2 gives the t1 row, asof None the t3 row.
#[test]
fn feature_as_of_t2_is_the_t1_row_and_unset_is_the_t3_row() {
    let store = feature_store();
    let far = at(12, 31, 0);
    let as_t2 = load(&store, &[aapl()], Some(t2()));
    let p = as_t2.feature(&aapl(), &gpa(), far).unwrap();
    assert!((p.value - 0.2).abs() < TOL);
    assert_eq!(p.period, "2023-09-30");
    assert_eq!(p.available_at, at(1, 2, 10));
    let latest = load(&store, &[aapl()], None);
    let p = latest.feature(&aapl(), &gpa(), far).unwrap();
    assert!((p.value - 0.3).abs() < TOL);
    assert_eq!(p.period, "2023-12-31");
    assert_eq!(p.available_at, at(2, 10, 10));
}

// R-725 edge: strict `before`; a row with available_at == before is not returned.
#[test]
fn feature_available_at_equal_to_before_is_not_returned() {
    let view = load(&feature_store(), &[aapl()], None);
    assert!(view.feature(&aapl(), &gpa(), at(1, 2, 10)).is_none());
    let p = view
        .feature(&aapl(), &gpa(), at(1, 2, 10) + chrono::Duration::seconds(1))
        .unwrap();
    assert_eq!(p.period, "2023-09-30");
    let between = view.feature(&aapl(), &gpa(), at(2, 10, 10)).unwrap();
    assert_eq!(between.period, "2023-09-30");
}

// R-725 edge: asof to the second; a row computed exactly at asof is known, one second later is not.
#[test]
fn feature_computed_at_asof_is_known_to_the_second() {
    let store = feature_store();
    let far = at(12, 31, 0);
    let at_t3 = load(&store, &[aapl()], Some(t3()));
    assert_eq!(
        at_t3.feature(&aapl(), &gpa(), far).unwrap().period,
        "2023-12-31"
    );
    let early = load(&store, &[aapl()], Some(t3() - chrono::Duration::seconds(1)));
    assert_eq!(
        early.feature(&aapl(), &gpa(), far).unwrap().period,
        "2023-09-30"
    );
}

// R-725 edge: no feature before the first computation, an unknown name, an unloaded symbol.
#[test]
fn feature_is_none_without_a_known_row_name_or_loaded_symbol() {
    let store = feature_store();
    let far = at(12, 31, 0);
    let before_any = load(&store, &[aapl()], Some(t1() - chrono::Duration::seconds(1)));
    assert!(before_any.feature(&aapl(), &gpa(), far).is_none());
    let view = load(&store, &[aapl()], None);
    assert!(view
        .feature(&aapl(), &FeatureName::new("sim_cosine").unwrap(), far)
        .is_none());
    assert!(view.feature(&spy(), &gpa(), far).is_none());
    let other = load(&store, &[spy()], None);
    assert!(other.feature(&aapl(), &gpa(), far).is_none());
}
