//! R-943: `put_universe_snapshot` leaves a date unstored after empty rows, and stores no
//! row of a batch that holds a symbol twice or a kind other than `etf` and `stock`.
//! Test-only: every case passes on the code of D58.
//! Cards: data-storage (no universe item applies); decisions D-235.

use chrono::NaiveDate;
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::UniverseMember;
use std::fmt::Debug;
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

fn d() -> NaiveDate {
    day(2024, 3, 1)
}

fn duplicate_batch() -> Vec<UniverseMember> {
    vec![
        member("SPY", "etf", true),
        member("QQQ", "etf", true),
        member("SPY", "etf", false),
    ]
}

fn assert_refused(store: &Store, rows: &[UniverseMember]) {
    let result = store.put_universe_snapshot(d(), rows);
    assert!(
        matches!(result, Err(StoreError::Sql(_))),
        "expected Sql error, got {result:?}"
    );
}

fn assert_marker<T: Debug + Clone + PartialEq + Eq>() {}

// R-943 (1)
#[test]
fn empty_rows_return_zero_and_leave_the_date_unstored() {
    let (_d, store) = open();
    assert_eq!(store.put_universe_snapshot(d(), &[]).unwrap(), 0);
    assert!(store.universe_on(d()).unwrap().is_empty());
    assert_eq!(store.first_universe_date().unwrap(), None);

    let rows = vec![member("SPY", "etf", true), member("AAPL", "stock", false)];
    assert_eq!(store.put_universe_snapshot(d(), &rows).unwrap(), 2);
    assert_eq!(
        flat(&store.universe_on(d()).unwrap()),
        vec![
            ("AAPL".to_string(), "stock".to_string(), false),
            ("SPY".to_string(), "etf".to_string(), true),
        ]
    );
}

// R-943 (2)
#[test]
fn a_symbol_twice_in_a_batch_refuses_the_whole_batch() {
    let (_d, store) = open();
    assert_refused(&store, &duplicate_batch());
    assert!(store.universe_on(d()).unwrap().is_empty());
    assert_eq!(store.first_universe_date().unwrap(), None);
    assert_eq!(
        store
            .put_universe_snapshot(d(), &[member("SPY", "etf", true)])
            .unwrap(),
        1
    );
}

// R-943 (3): the kind list is case-sensitive.
#[test]
fn a_kind_other_than_etf_and_stock_refuses_the_whole_batch() {
    let (_d, store) = open();
    for kind in ["bond", "ETF", "Stock", ""] {
        let rows = vec![member("SPY", "etf", true), member("TLT", kind, true)];
        assert_refused(&store, &rows);
        assert!(
            store.universe_on(d()).unwrap().is_empty(),
            "rows stored after kind {kind:?}"
        );
        assert_eq!(store.first_universe_date().unwrap(), None);
    }
}

// R-943 (4)
#[test]
fn a_refused_batch_leaves_another_date_untouched() {
    let (_d, store) = open();
    let other = day(2024, 2, 29);
    assert_eq!(
        store
            .put_universe_snapshot(other, &[member("SPY", "etf", true)])
            .unwrap(),
        1
    );
    assert_refused(&store, &duplicate_batch());
    assert_eq!(
        flat(&store.universe_on(other).unwrap()),
        vec![("SPY".to_string(), "etf".to_string(), true)]
    );
    assert!(store.universe_on(d()).unwrap().is_empty());
    assert_eq!(store.first_universe_date().unwrap(), Some(other));
}

// R-943 (5): symbols in byte order.
#[test]
fn symbols_are_returned_in_byte_order() {
    let (_d, store) = open();
    let rows: Vec<UniverseMember> = ["b", "B", "A1", "A"]
        .iter()
        .map(|s| member(s, "stock", true))
        .collect();
    assert_eq!(store.put_universe_snapshot(d(), &rows).unwrap(), 4);
    let symbols: Vec<String> = store
        .universe_on(d())
        .unwrap()
        .into_iter()
        .map(|m| m.symbol)
        .collect();
    assert_eq!(symbols, vec!["A", "A1", "B", "b"]);
}

// R-943 (6)
#[test]
fn universe_member_is_debug_clone_eq() {
    assert_marker::<UniverseMember>();
}
