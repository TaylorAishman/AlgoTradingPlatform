//! V42 (R-1016): the trial hash of a `Stock` tool backtest holds neither the family nor the
//! survivorship label, and a labelled family is no strategy ID.
//! Card items: `run_and_record`, `trial_hash`, `Invalid`, `tool_context`, `registry::build`,
//! `calendar`, `backtest_family`, `trials` (D-332, D-139, S1-R32).

mod common;

use common::{fetched_at, request, store, SYMBOLS};
use pt_config::config::{parse, Config};
use pt_core::clock::FixedClock;
use pt_strategy::registry;
use pt_validate::error::ValidateError;
use pt_validate::runner::{run_and_record, trial_hash, BacktestRequest};
use std::sync::Arc;

const STOCK_ID: &str = "alpha101-101-v1";
const LABELLED: &str = "alpha101-101-v1+survivorship-biased";
const STOCK_HASH: &str = "6be2dc8605389856f103ebff909ca04069f3cf99989baee6f4dd808331605802";
const ETF_HASH: &str = "c8ab413eab2adaee639b875b5044f331d304b9c3b9068b36a316fd93846b9c47";

/// The stock fixture: the text of `common::config()` with S1 and S2 as `[[stocks]]`.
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
    parse(&text).expect("fixture config parses")
}

fn request_for(id: &str) -> BacktestRequest {
    BacktestRequest {
        strategy: id.into(),
        ..request()
    }
}

/// The `params_canonical()` of `registry::build(id, &ctx)` for the stock fixture.
fn params_of(cfg: &Config, store: &pt_store::db::Store, id: &str) -> String {
    let calendar = Arc::new(store.calendar().expect("calendar"));
    let ctx = pt_agent::context::tool_context(cfg, calendar).expect("context");
    registry::build(id, &ctx)
        .expect("registry id builds")
        .params_canonical()
}

#[test]
fn a_stock_tool_hash_is_over_the_empty_params_text() {
    // R-1016 (1)
    let store = store();
    let cfg = stock_config();
    let req = request_for(STOCK_ID);
    let p = params_of(&cfg, &store, STOCK_ID);
    assert_eq!(p, "");
    let out = run_and_record(&store, &cfg, &req, &FixedClock(fetched_at())).expect("run");
    assert_eq!(out.trial_hash, trial_hash(&cfg, &req, &p));
    assert_eq!(out.trial_hash, STOCK_HASH);
}

#[test]
fn a_stock_tool_registers_its_trial_under_the_labelled_family_only() {
    // R-1016 (2)
    let store = store();
    let out = run_and_record(
        &store,
        &stock_config(),
        &request_for(STOCK_ID),
        &FixedClock(fetched_at()),
    )
    .expect("run");
    assert_eq!(store.backtest_family(out.run_id).expect("family"), LABELLED);
    let trials = store.trials(LABELLED).expect("trials");
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].trial_hash, STOCK_HASH);
    assert!(store.trials(STOCK_ID).expect("plain family").is_empty());
}

#[test]
fn an_etf_tool_hash_is_over_its_params_text_and_its_family_is_its_id() {
    // R-1016 (3)
    let store = store();
    let cfg = stock_config();
    let req = request_for("sma10-v1");
    let p = params_of(&cfg, &store, "sma10-v1");
    assert_eq!(p, "months=10");
    let out = run_and_record(&store, &cfg, &req, &FixedClock(fetched_at())).expect("run");
    assert_eq!(out.trial_hash, trial_hash(&cfg, &req, "months=10"));
    assert_eq!(out.trial_hash, ETF_HASH);
    assert_eq!(
        store.backtest_family(out.run_id).expect("family"),
        "sma10-v1"
    );
}

#[test]
fn a_labelled_family_is_refused_as_a_strategy_and_registers_nothing() {
    // R-1016 (4)
    let store = store();
    let err = run_and_record(
        &store,
        &stock_config(),
        &request_for(LABELLED),
        &FixedClock(fetched_at()),
    )
    .expect_err("a labelled family is no ID");
    match err {
        ValidateError::Invalid(msg) => assert!(
            msg.contains("unknown strategy \"alpha101-101-v1+survivorship-biased\""),
            "message: {msg}"
        ),
        other => panic!("expected Invalid, got {other:?}"),
    }
    assert!(store.trials(LABELLED).expect("labelled").is_empty());
    assert!(store.trials(STOCK_ID).expect("plain").is_empty());
}
