//! R-732: `snapshot_universe` records each configured instrument with its kind and its latest
//! tradable flag. Digest items: D-139, S155-X09, S154-X12 (no formulas; the requirement's example).

use chrono::{DateTime, NaiveDate, Utc};
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_data::snapshot::snapshot_universe;
use pt_store::db::Store;
use pt_store::market::AssetSnapshot;
use pt_store::pit::UniverseMember;

fn date(s: &str) -> NaiveDate {
    s.parse().unwrap()
}

fn instant(s: &str) -> DateTime<Utc> {
    s.parse().unwrap()
}

fn config(with_stock: bool) -> Config {
    let mut text = String::from(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n",
    );
    if with_stock {
        text.push_str("\n[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n");
    }
    parse(&text).expect("config parses")
}

fn put_asset(store: &Store, symbol: &str, tradable: bool, at: &str) {
    store
        .put_asset_snapshot(
            &AssetSnapshot {
                symbol: Symbol::new(symbol).unwrap(),
                tradable,
                shortable: true,
                easy_to_borrow: true,
            },
            instant(at),
        )
        .unwrap();
}

fn member(symbol: &str, kind: &str, tradable: bool) -> UniverseMember {
    UniverseMember {
        symbol: symbol.to_string(),
        kind: kind.to_string(),
        tradable,
    }
}

// R-732: the example: stock AAPL not tradable, etf SPY tradable; 2 rows stored; a second call
// returns 0 and keeps the rows.
#[test]
fn records_kind_and_tradable_and_second_call_returns_zero() {
    let store = Store::open_in_memory().unwrap();
    put_asset(&store, "SPY", true, "2024-02-01T00:00:00Z");
    put_asset(&store, "AAPL", false, "2024-02-01T00:00:00Z");
    let cfg = config(true);
    let d = date("2024-03-01");

    assert_eq!(snapshot_universe(&store, &cfg, d).unwrap(), 2);
    assert_eq!(
        store.universe_on(d).unwrap(),
        vec![member("AAPL", "stock", false), member("SPY", "etf", true)]
    );
    assert_eq!(snapshot_universe(&store, &cfg, d).unwrap(), 0);
    assert_eq!(
        store.universe_on(d).unwrap(),
        vec![member("AAPL", "stock", false), member("SPY", "etf", true)]
    );
}

// R-732: a symbol without an asset snapshot is stored with tradable 0.
#[test]
fn symbol_without_asset_snapshot_is_stored_not_tradable() {
    let store = Store::open_in_memory().unwrap();
    put_asset(&store, "SPY", true, "2024-02-01T00:00:00Z");
    let cfg = config(true);
    let d = date("2024-03-01");

    assert_eq!(snapshot_universe(&store, &cfg, d).unwrap(), 2);
    assert_eq!(
        store.universe_on(d).unwrap(),
        vec![member("AAPL", "stock", false), member("SPY", "etf", true)]
    );
}

// R-732: the latest asset snapshot decides the tradable flag.
#[test]
fn latest_asset_snapshot_decides_tradable() {
    let store = Store::open_in_memory().unwrap();
    put_asset(&store, "SPY", true, "2024-01-01T00:00:00Z");
    put_asset(&store, "SPY", false, "2024-02-01T00:00:00Z");
    put_asset(&store, "AAPL", false, "2024-01-01T00:00:00Z");
    put_asset(&store, "AAPL", true, "2024-02-01T00:00:00Z");
    let d = date("2024-03-01");

    assert_eq!(snapshot_universe(&store, &config(true), d).unwrap(), 2);
    assert_eq!(
        store.universe_on(d).unwrap(),
        vec![member("AAPL", "stock", true), member("SPY", "etf", false)]
    );
}

// R-732: a symbol that `[[stocks]]` does not name is an etf (negative case: no stocks at all).
#[test]
fn symbol_not_in_stocks_is_etf() {
    let store = Store::open_in_memory().unwrap();
    put_asset(&store, "SPY", true, "2024-02-01T00:00:00Z");
    put_asset(&store, "AAPL", true, "2024-02-01T00:00:00Z");
    let d = date("2024-03-01");

    assert_eq!(snapshot_universe(&store, &config(false), d).unwrap(), 2);
    assert_eq!(
        store.universe_on(d).unwrap(),
        vec![member("AAPL", "etf", true), member("SPY", "etf", true)]
    );
}

// R-732: a snapshot of one date does not block another date.
#[test]
fn another_date_is_snapshotted_separately() {
    let store = Store::open_in_memory().unwrap();
    put_asset(&store, "SPY", true, "2024-02-01T00:00:00Z");
    let cfg = config(true);

    assert_eq!(
        snapshot_universe(&store, &cfg, date("2024-03-01")).unwrap(),
        2
    );
    assert_eq!(
        snapshot_universe(&store, &cfg, date("2024-03-04")).unwrap(),
        2
    );
    assert_eq!(store.universe_on(date("2024-03-04")).unwrap().len(), 2);
}
