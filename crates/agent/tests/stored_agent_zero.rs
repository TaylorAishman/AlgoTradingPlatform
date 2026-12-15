//! R-1009: `StoredAgent` builds and calls only the entries of positive weight of the stored
//! allocation (D-323, D-126).

use std::sync::Arc;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::context::tool_context;
use pt_agent::stored::StoredAgent;
use pt_config::config::{parse, Config};
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_strategy::error::StrategyError;
use pt_strategy::registry;
use pt_strategy::strategy::Strategy;

/// A product of a weight and a signal of -1, 0 or 1 is exact to f64 rounding.
const TOL: f64 = 1e-12;
const AGENT: &str = "agent-under-test";

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("a date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("a symbol")
}

fn config() -> Config {
    let universe: String = ["SPY", "TLT"]
        .iter()
        .map(|s| {
            format!(
                "[[universe]]\nsymbol = \"{s}\"\nasset_class = \"equity\"\nshortable = true\n\n"
            )
        })
        .collect();
    parse(&format!(
        "{universe}[strategy]\nrisk_free_symbol = \"BIL\"\nlookback_months = [1]\n\n\
[agent]\nenabled = true\ntools = [\"tsmom-v1\"]\n\n\
[model]\nendpoint = \"http://127.0.0.1:1\"\nname = \"m\"\n\
weights_sha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n\
training_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n"
    ))
    .expect("the config parses")
}

fn store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_sessions(&[day(2024, 1, 31), day(2024, 2, 28), day(2024, 2, 29)])
        .expect("sessions");
    store
}

fn put(store: &Store, seed: i64, session: NaiveDate, status: &str, json: &str) {
    let created_at: DateTime<Utc> = DateTime::parse_from_rfc3339("2024-02-29T22:30:00Z")
        .expect("an instant")
        .with_timezone(&Utc);
    let stored = store
        .put_proposal(&NewProposal {
            agent_id: AGENT,
            session,
            seed,
            bundle_sha256: "b",
            status,
            reason: None,
            allocation_json: Some(json),
            allocatable_json: "[]",
            created_at,
        })
        .expect("a proposal is stored");
    assert!(stored);
}

/// SPY rises, TLT falls and BIL is flat from the month end 2024-01-31 to 2024-02-29, so
/// `tsmom-v1` signals 1 for SPY and -1 for TLT on 2024-02-29.
fn view() -> MemoryView {
    let mut view = MemoryView::new();
    for (symbol, then, now) in [
        ("SPY", 100.0, 110.0),
        ("TLT", 100.0, 90.0),
        ("BIL", 100.0, 100.0),
    ] {
        view.push_adj_close(&sym(symbol), day(2024, 1, 31), then);
        view.push_adj_close(&sym(symbol), day(2024, 2, 29), now);
    }
    view
}

fn universe() -> Vec<Symbol> {
    vec![sym("SPY"), sym("TLT")]
}

fn agent<'a>(store: &'a Store, cfg: &'a Config) -> StoredAgent<'a> {
    StoredAgent::new(store, cfg, AGENT.to_string(), day(2024, 1, 31)).expect("a stored agent")
}

fn signals_of(text: &str) -> Result<SignalSet, StrategyError> {
    let (store, cfg) = (store(), config());
    put(&store, 1, day(2024, 2, 29), "valid", text);
    agent(&store, &cfg).signals(&universe(), day(2024, 2, 29), &view())
}

fn assert_signal(set: &SignalSet, symbol: &str, expected: f64) {
    let got = set.signals[&sym(symbol)];
    assert!(
        (got - expected).abs() <= TOL,
        "{symbol}: {got} vs {expected}"
    );
}

#[test]
fn a_weight_zero_unknown_entry_beside_weight_one_equals_the_registry_set() {
    // R-1009 (1), D-323
    let set = signals_of(r#"{"allocation":{"nope-v1":"0","tsmom-v1":"1"},"cash":"0"}"#)
        .expect("a weight 0 entry is not built");
    let (store, cfg) = (store(), config());
    let calendar = store.calendar().expect("a calendar");
    let ctx = tool_context(&cfg, Arc::new(calendar)).expect("a context");
    let expected = registry::build("tsmom-v1", &ctx)
        .expect("tsmom-v1 builds")
        .signals(&universe(), day(2024, 2, 29), &view())
        .expect("the registry set");
    assert_eq!(set.asof, expected.asof);
    assert_eq!(
        set.signals.keys().collect::<Vec<_>>(),
        expected.signals.keys().collect::<Vec<_>>()
    );
    assert_eq!(set.ineligible, expected.ineligible);
    assert_signal(&set, "SPY", expected.signals[&sym("SPY")]);
    assert_signal(&set, "TLT", expected.signals[&sym("TLT")]);
    assert_signal(&set, "SPY", 1.0);
    assert_signal(&set, "TLT", -1.0);
}

#[test]
fn a_weight_zero_unknown_entry_alone_with_cash_one_signals_zero() {
    // R-1009 (2)
    let set = signals_of(r#"{"allocation":{"nope-v1":"0"},"cash":"1"}"#).expect("Ok");
    assert_eq!(set.signals.len(), 2);
    assert_signal(&set, "SPY", 0.0);
    assert_signal(&set, "TLT", 0.0);
    assert!(set.ineligible.is_empty());
}

#[test]
fn a_weight_zero_unknown_entry_beside_weight_point_six_is_not_built() {
    // R-1009 (3)
    let set = signals_of(r#"{"allocation":{"nope-v1":"0","tsmom-v1":"0.6"},"cash":"0.4"}"#)
        .expect("a weight 0 entry is not built");
    assert_eq!(set.signals.len(), 2);
    assert_signal(&set, "SPY", 0.6);
    assert_signal(&set, "TLT", -0.6);
}

#[test]
fn a_positive_weight_unknown_entry_is_still_refused() {
    // R-1009 (4)
    let err = signals_of(r#"{"allocation":{"nope-v1":"0.4","tsmom-v1":"0.6"},"cash":"0"}"#)
        .expect_err("an unknown id of positive weight is refused");
    assert_eq!(
        err,
        StrategyError::Invalid("unknown strategy \"nope-v1\"".to_string())
    );
}
