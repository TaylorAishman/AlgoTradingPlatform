//! V40 (R-1014): `run_and_record` runs each of the sixteen registry IDs on the stock
//! fixture and records it under the family of its kind.
//! Card items: `registry::IDS`, `registry::kind`, `Store::backtest_family`,
//! `Store::trials`, `Fill` (D-139, D-140, D-332).

mod common;

use common::{fetched_at, request, store, SYMBOLS};
use pt_config::config::{parse, Config};
use pt_core::clock::FixedClock;
use pt_strategy::registry::{self, UniverseKind};
use pt_validate::runner::{run_and_record, BacktestRequest};

const ETF_IDS: [&str; 8] = [
    "tsmom-v1",
    "bh-volscaled-v1",
    "tsmom-combo-v1",
    "sma10-v1",
    "trend-ema-v1",
    "xsmom-v1",
    "erc-v1",
    "pairs-ggr-v1",
];
const STOCK_IDS: [&str; 8] = [
    "alpha101-006-v1",
    "alpha101-009-v1",
    "alpha101-012-v1",
    "alpha101-023-v1",
    "alpha101-101-v1",
    "gpa-v1",
    "lazy-prices-v1",
    "sestm-v1",
];
const ETF_SYMBOLS: [&str; 3] = ["S3", "S4", "S5"];
const STOCK_SYMBOLS: [&str; 2] = ["S1", "S2"];
const ETF_WITH_FILLS: [&str; 3] = ["tsmom-v1", "bh-volscaled-v1", "erc-v1"];
const STOCK_WITH_FILLS: [&str; 3] = ["alpha101-009-v1", "alpha101-023-v1", "alpha101-101-v1"];
const SUFFIX: &str = "+survivorship-biased";

/// The research fixture with S1 and S2 named as stocks; S3 to S5 stay ETFs.
fn stock_config() -> Config {
    let mut text = String::new();
    for s in SYMBOLS {
        text.push_str(&format!(
            "[[universe]]\nsymbol = \"{s}\"\nasset_class = \"equity\"\nshortable = true\n\n"
        ));
    }
    for (s, cik) in [("S1", "1001"), ("S2", "1002")] {
        text.push_str(&format!(
            "[[stocks]]\nsymbol = \"{s}\"\ncik = \"{cik}\"\nsic = 3571\n\n"
        ));
    }
    text.push_str(
        "[data]\nfeed = \"csv:synth\"\n\n\
         [strategy]\nlookback_months = [1]\nvol_min_obs = 10\nvol_max_obs = 40\n\n\
         [sizing]\nmax_weight = 0.3\n\n\
         [risk]\nmax_order_notional = 1000000\n",
    );
    parse(&text).expect("stock fixture config parses")
}

fn request_for(id: &str) -> BacktestRequest {
    BacktestRequest {
        strategy: id.into(),
        ..request()
    }
}

/// Run `id` on a fresh store; check the family, the trial and the other family.
/// Returns the symbols of the fills.
fn run_and_check(id: &str, family: &str, other: &str) -> Vec<String> {
    let store = store();
    let clock = FixedClock(fetched_at());
    let out = run_and_record(&store, &stock_config(), &request_for(id), &clock)
        .unwrap_or_else(|e| panic!("{id}: {e}"));
    assert_eq!(out.metrics.n_obs, 216, "{id}");
    assert_eq!(store.backtest_family(out.run_id).expect("family"), family);
    let trials = store.trials(family).expect("trials");
    assert_eq!(trials.len(), 1, "{id}");
    assert_eq!(trials[0].family, family);
    assert_eq!(trials[0].trial_hash, out.trial_hash, "{id}");
    assert_eq!(trials[0].runs, 1, "{id}");
    assert!(store.trials(other).expect("other").is_empty(), "{id}");
    out.result
        .fills
        .iter()
        .map(|(_, f)| f.symbol.to_string())
        .collect()
}

#[test]
fn the_sixteen_ids_are_the_eight_etf_and_the_eight_stock_ids() {
    // R-1014: the lists of this file cover `IDS` exactly, with the kinds stated.
    let mut listed: Vec<&str> = ETF_IDS.iter().chain(STOCK_IDS.iter()).copied().collect();
    listed.sort_unstable();
    let mut ids: Vec<&str> = registry::IDS.to_vec();
    ids.sort_unstable();
    assert_eq!(ids, listed);
    assert!(ETF_IDS
        .iter()
        .all(|id| registry::kind(id) == Some(UniverseKind::Etf)));
    assert!(STOCK_IDS
        .iter()
        .all(|id| registry::kind(id) == Some(UniverseKind::Stock)));
}

#[test]
fn each_etf_id_is_recorded_under_its_plain_family_and_trades_etfs_only() {
    // R-1014
    for id in ETF_IDS {
        let other = format!("{id}{SUFFIX}");
        let symbols = run_and_check(id, id, &other);
        assert!(
            symbols.iter().all(|s| ETF_SYMBOLS.contains(&s.as_str())),
            "{id}: {symbols:?}"
        );
        if ETF_WITH_FILLS.contains(&id) {
            assert!(!symbols.is_empty(), "{id} has no fill");
        }
    }
}

#[test]
fn each_stock_id_is_recorded_under_its_biased_family_and_trades_stocks_only() {
    // R-1014
    for id in STOCK_IDS {
        let family = format!("{id}{SUFFIX}");
        let symbols = run_and_check(id, &family, id);
        assert!(
            symbols.iter().all(|s| STOCK_SYMBOLS.contains(&s.as_str())),
            "{id}: {symbols:?}"
        );
        if STOCK_WITH_FILLS.contains(&id) {
            assert!(!symbols.is_empty(), "{id} has no fill");
        }
    }
}

#[test]
fn an_id_outside_the_sixteen_is_refused_and_registers_no_trial() {
    // R-1014 edge: an ID outside the sixteen is R-846.
    let store = store();
    let clock = FixedClock(fetched_at());
    let err = run_and_record(&store, &stock_config(), &request_for("nope"), &clock)
        .expect_err("unknown id");
    assert!(
        err.to_string().contains("unknown strategy \"nope\""),
        "{err}"
    );
    assert!(store.trials("nope").expect("trials").is_empty());
}
