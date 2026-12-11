//! R-719: `put_universe_snapshot` writes a date once; `universe_on` orders by symbol;
//! `first_universe_date` is the earliest stored date or `None`.
//! Cards: backtest-methodology (no universe formula applies); decisions D-139, S155-X09.
//! Assumed shape (architecture 6.3 names `UniverseMember` and gives only the columns of
//! `universe_snapshots`): `UniverseMember { symbol: String, kind: String, tradable: bool }`
//! in `pt_store::pit`, with `kind` the text `etf` or `stock`.

use chrono::NaiveDate;
use pt_store::db::Store;
use pt_store::pit::UniverseMember;
use tempfile::TempDir;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn open() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    (dir, store)
}

fn member(symbol: &str, kind: &str, tradable: bool) -> UniverseMember {
    UniverseMember {
        symbol: symbol.to_string(),
        kind: kind.to_string(),
        tradable,
    }
}

fn flat(rows: &[UniverseMember]) -> Vec<(String, String, bool)> {
    rows.iter()
        .map(|m| (m.symbol.clone(), m.kind.clone(), m.tradable))
        .collect()
}

fn first_rows() -> Vec<UniverseMember> {
    vec![member("SPY", "etf", true), member("AAPL", "stock", true)]
}

fn expected_first() -> Vec<(String, String, bool)> {
    vec![
        ("AAPL".to_string(), "stock".to_string(), true),
        ("SPY".to_string(), "etf".to_string(), true),
    ]
}

#[test]
fn first_put_of_a_date_returns_row_count_and_universe_on_orders_by_symbol() {
    let (_d, store) = open();
    let n = store
        .put_universe_snapshot(day(2024, 3, 1), &first_rows())
        .unwrap();
    assert_eq!(n, 2);
    let got = store.universe_on(day(2024, 3, 1)).unwrap();
    assert_eq!(flat(&got), expected_first());
}

#[test]
fn second_put_for_a_stored_date_returns_zero_and_keeps_the_first_rows() {
    let (_d, store) = open();
    store
        .put_universe_snapshot(day(2024, 3, 1), &first_rows())
        .unwrap();
    let other = vec![
        member("QQQ", "etf", false),
        member("MSFT", "stock", true),
        member("AAPL", "stock", false),
    ];
    let n = store
        .put_universe_snapshot(day(2024, 3, 1), &other)
        .unwrap();
    assert_eq!(n, 0);
    let got = store.universe_on(day(2024, 3, 1)).unwrap();
    assert_eq!(flat(&got), expected_first());
}

#[test]
fn first_universe_date_is_the_stored_date() {
    let (_d, store) = open();
    store
        .put_universe_snapshot(day(2024, 3, 1), &first_rows())
        .unwrap();
    assert_eq!(store.first_universe_date().unwrap(), Some(day(2024, 3, 1)));
}

#[test]
fn empty_store_has_no_first_date_and_an_empty_universe() {
    let (_d, store) = open();
    assert_eq!(store.first_universe_date().unwrap(), None);
    assert!(store.universe_on(day(2024, 3, 1)).unwrap().is_empty());
}

#[test]
fn universe_on_an_unstored_date_is_empty_when_another_date_is_stored() {
    let (_d, store) = open();
    store
        .put_universe_snapshot(day(2024, 3, 1), &first_rows())
        .unwrap();
    assert!(store.universe_on(day(2024, 3, 2)).unwrap().is_empty());
}

#[test]
fn a_later_date_is_stored_independently_and_the_first_date_stays_the_earliest() {
    let (_d, store) = open();
    store
        .put_universe_snapshot(day(2024, 3, 4), &[member("QQQ", "etf", false)])
        .unwrap();
    let n = store
        .put_universe_snapshot(day(2024, 3, 1), &first_rows())
        .unwrap();
    assert_eq!(n, 2);
    assert_eq!(store.first_universe_date().unwrap(), Some(day(2024, 3, 1)));
    let later = store.universe_on(day(2024, 3, 4)).unwrap();
    assert_eq!(
        flat(&later),
        vec![("QQQ".to_string(), "etf".to_string(), false)]
    );
    let first = store.universe_on(day(2024, 3, 1)).unwrap();
    assert_eq!(flat(&first), expected_first());
}
