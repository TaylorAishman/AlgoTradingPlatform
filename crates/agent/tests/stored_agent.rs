//! R-756: `StoredAgent` signals the blend of the effective allocation of the primary seed at the
//! signal date (D-125, D-126, D-129). The primary seed is the first of `[model] seeds`.

use std::collections::BTreeMap;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::proposal::{to_json, Allocation};
use pt_agent::stored::StoredAgent;
use pt_config::config::{parse, Config};
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_strategy::error::StrategyError;
use pt_strategy::strategy::Strategy;
use rust_decimal::Decimal;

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

fn allocation(id: &str, weight: &str, cash: &str) -> String {
    to_json(&Allocation {
        weights: BTreeMap::from([(id.to_string(), weight.parse::<Decimal>().expect("decimal"))]),
        cash: cash.parse::<Decimal>().expect("decimal"),
    })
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

/// Every universe symbol signals 0, within `TOL`.
fn assert_all_zero(set: &SignalSet) {
    assert_eq!(set.signals.len(), 2);
    assert!(set.signals[&sym("SPY")].abs() <= TOL);
    assert!(set.signals[&sym("TLT")].abs() <= TOL);
}

fn agent<'a>(store: &'a Store, cfg: &'a Config) -> StoredAgent<'a> {
    StoredAgent::new(store, cfg, AGENT.to_string(), day(2024, 1, 31)).expect("a stored agent")
}

#[test]
fn signals_are_the_weighted_signals_of_the_primary_seed_allocation() {
    let (store, cfg) = (store(), config());
    put(
        &store,
        1,
        day(2024, 2, 29),
        "valid",
        &allocation("tsmom-v1", "0.6", "0.4"),
    );
    let set = agent(&store, &cfg)
        .signals(&universe(), day(2024, 2, 29), &view())
        .expect("signals");
    assert_eq!(set.signals.len(), 2);
    assert!((set.signals[&sym("SPY")] - 0.6).abs() <= TOL);
    assert!((set.signals[&sym("TLT")] + 0.6).abs() <= TOL);
}

#[test]
fn a_proposal_of_an_earlier_session_is_in_force_at_a_later_signal_date() {
    let (store, cfg) = (store(), config());
    put(
        &store,
        1,
        day(2024, 1, 31),
        "valid",
        &allocation("tsmom-v1", "0.6", "0.4"),
    );
    let set = agent(&store, &cfg)
        .signals(&universe(), day(2024, 2, 29), &view())
        .expect("signals");
    assert_eq!(set.signals.len(), 2);
    assert!((set.signals[&sym("SPY")] - 0.6).abs() <= TOL);
    assert!((set.signals[&sym("TLT")] + 0.6).abs() <= TOL);
}

#[test]
fn before_the_proposal_session_every_symbol_signals_zero() {
    let (store, cfg) = (store(), config());
    put(
        &store,
        1,
        day(2024, 2, 29),
        "valid",
        &allocation("tsmom-v1", "0.6", "0.4"),
    );
    let set = agent(&store, &cfg)
        .signals(&universe(), day(2024, 2, 28), &view())
        .expect("signals");
    assert_all_zero(&set);
}

#[test]
fn a_valid_proposal_of_another_seed_is_not_used() {
    let (store, cfg) = (store(), config());
    put(
        &store,
        2,
        day(2024, 2, 29),
        "valid",
        &allocation("tsmom-v1", "1.0", "0"),
    );
    let set = agent(&store, &cfg)
        .signals(&universe(), day(2024, 2, 29), &view())
        .expect("signals");
    assert_all_zero(&set);
}

#[test]
fn an_invalid_primary_proposal_is_not_used() {
    let (store, cfg) = (store(), config());
    put(
        &store,
        1,
        day(2024, 2, 29),
        "invalid",
        &allocation("tsmom-v1", "0.6", "0.4"),
    );
    let set = agent(&store, &cfg)
        .signals(&universe(), day(2024, 2, 29), &view())
        .expect("signals");
    assert_all_zero(&set);
}

#[test]
fn an_allocation_naming_an_unbuildable_id_is_invalid() {
    let (store, cfg) = (store(), config());
    put(
        &store,
        1,
        day(2024, 2, 29),
        "valid",
        &allocation("nope-v1", "0.6", "0.4"),
    );
    let err = agent(&store, &cfg)
        .signals(&universe(), day(2024, 2, 29), &view())
        .expect_err("an unknown id is refused");
    assert_eq!(
        err,
        StrategyError::Invalid("unknown strategy \"nope-v1\"".to_string())
    );
}

#[test]
fn id_is_the_agent_id() {
    let (store, cfg) = (store(), config());
    assert_eq!(agent(&store, &cfg).id(), AGENT);
}

#[test]
fn params_canonical_is_the_primary_seed() {
    let (store, cfg) = (store(), config());
    assert_eq!(agent(&store, &cfg).params_canonical(), "seed=1");
}
