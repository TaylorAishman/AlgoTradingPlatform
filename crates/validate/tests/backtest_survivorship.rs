//! V29 (R-847): a backtest of a `Stock` tool is stored under the family
//! `<id>+survivorship-biased`; an `Etf` tool keeps its plain family.
//! Card items: `registry::kind`, `Store::trials` (D-139).

mod common;

use common::{config, request, store};
use pt_config::config::{parse, Config};
use pt_core::clock::FixedClock;
use pt_validate::runner::{run_and_record, BacktestRequest};

const STOCK_ID: &str = "alpha101-101-v1";
const STOCK_FAMILY: &str = "alpha101-101-v1+survivorship-biased";

fn clock() -> FixedClock {
    FixedClock(common::fetched_at())
}

fn request_for(id: &str) -> BacktestRequest {
    BacktestRequest {
        strategy: id.into(),
        ..request()
    }
}

/// The research fixture with S1 and S2 named as stocks; S3 to S5 stay ETFs.
fn stock_config() -> Config {
    let base = config();
    assert!(base.stocks.is_empty());
    let mut text = String::new();
    for s in common::SYMBOLS {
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

#[test]
fn a_stock_tool_trial_is_stored_under_the_survivorship_biased_family() {
    // R-847
    let store = store();
    let out =
        run_and_record(&store, &stock_config(), &request_for(STOCK_ID), &clock()).expect("run");
    let trials = store.trials(STOCK_FAMILY).expect("trials");
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].family, STOCK_FAMILY);
    assert_eq!(trials[0].trial_hash, out.trial_hash);
    assert_eq!(trials[0].runs, 1);
    assert_eq!(trials[0].n_obs as usize, out.metrics.n_obs);
}

#[test]
fn a_stock_tool_registers_no_trial_under_its_plain_family() {
    // R-847 negative
    let store = store();
    run_and_record(&store, &stock_config(), &request_for(STOCK_ID), &clock()).expect("run");
    assert!(store.trials(STOCK_ID).expect("plain").is_empty());
}

#[test]
fn a_stock_tool_backtest_is_stored_under_the_survivorship_biased_family() {
    // R-847: the stored backtest, not only its trial.
    let store = store();
    let out =
        run_and_record(&store, &stock_config(), &request_for(STOCK_ID), &clock()).expect("run");
    assert_eq!(
        store.backtest_family(out.run_id).expect("family"),
        STOCK_FAMILY
    );
}

#[test]
fn a_repeated_stock_run_adds_to_runs_of_the_biased_family() {
    // R-847 with the landed repeat rule of R-846
    let store = store();
    let cfg = stock_config();
    run_and_record(&store, &cfg, &request_for(STOCK_ID), &clock()).expect("first");
    run_and_record(&store, &cfg, &request_for(STOCK_ID), &clock()).expect("second");
    let trials = store.trials(STOCK_FAMILY).expect("trials");
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].runs, 2);
    assert!(store.trials(STOCK_ID).expect("plain").is_empty());
}

#[test]
fn an_etf_tool_keeps_its_plain_family_with_the_stock_config() {
    // R-847: an `Etf` tool is not labelled.
    let store = store();
    let out =
        run_and_record(&store, &stock_config(), &request_for("sma10-v1"), &clock()).expect("run");
    assert_eq!(store.trials("sma10-v1").expect("plain").len(), 1);
    assert!(store
        .trials("sma10-v1+survivorship-biased")
        .expect("biased")
        .is_empty());
    assert_eq!(
        store.backtest_family(out.run_id).expect("family"),
        "sma10-v1"
    );
}

#[test]
fn tsmom_keeps_its_plain_family() {
    // R-847: the landed `Etf` tools are unchanged.
    let store = store();
    let out = run_and_record(&store, &config(), &request(), &clock()).expect("run");
    assert_eq!(
        store.backtest_family(out.run_id).expect("family"),
        "tsmom-v1"
    );
    assert!(store
        .trials("tsmom-v1+survivorship-biased")
        .expect("biased")
        .is_empty());
}
