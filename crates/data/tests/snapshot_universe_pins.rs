//! R-1005: `snapshot_universe` takes the tradable flag from the latest stored asset snapshot
//! when the row is written, whatever its fetch time, and never rewrites a stored date.
//! Digest items: D-318, D-139, S155-X09, S154-X12 (no formulas; the requirement's cases).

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

fn config() -> Config {
    parse(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n",
    )
    .expect("config parses")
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

// R-1005 (1): a snapshot fetched after the date counts: SPY is stored not tradable.
#[test]
fn asset_snapshot_fetched_after_the_date_decides_tradable() {
    let store = Store::open_in_memory().unwrap();
    put_asset(&store, "SPY", true, "2024-02-01T00:00:00Z");
    put_asset(&store, "SPY", false, "2024-03-05T00:00:00Z");
    put_asset(&store, "AAPL", true, "2024-02-01T00:00:00Z");
    let d = date("2024-03-01");

    assert_eq!(snapshot_universe(&store, &config(), d).unwrap(), 2);
    assert_eq!(
        store.universe_on(d).unwrap(),
        vec![member("AAPL", "stock", true), member("SPY", "etf", false)]
    );
}

// R-1005 (2): a stored date is not rewritten by a later asset snapshot, and a new date reads
// the later snapshot.
#[test]
fn stored_date_is_not_rewritten_and_a_new_date_reads_the_later_snapshot() {
    let store = Store::open_in_memory().unwrap();
    put_asset(&store, "SPY", true, "2024-02-01T00:00:00Z");
    put_asset(&store, "AAPL", true, "2024-02-01T00:00:00Z");
    let cfg = config();
    let first = date("2024-03-01");
    let second = date("2024-03-04");

    assert_eq!(snapshot_universe(&store, &cfg, first).unwrap(), 2);
    put_asset(&store, "SPY", false, "2024-03-05T00:00:00Z");

    assert_eq!(snapshot_universe(&store, &cfg, first).unwrap(), 0);
    assert_eq!(
        store.universe_on(first).unwrap(),
        vec![member("AAPL", "stock", true), member("SPY", "etf", true)]
    );
    assert_eq!(snapshot_universe(&store, &cfg, second).unwrap(), 2);
    assert_eq!(
        store.universe_on(second).unwrap(),
        vec![member("AAPL", "stock", true), member("SPY", "etf", false)]
    );
}
