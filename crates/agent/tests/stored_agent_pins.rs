//! R-1008: `StoredAgent` takes `model.seeds[0]` as the primary seed, refuses an unusable
//! first seed or a store without sessions, does not read `start`, signals 0 under an
//! all-cash or absent allocation and returns a refused stored text as `Invalid`
//! (D-321, D-125, D-129).

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::error::AgentError;
use pt_agent::stored::StoredAgent;
use pt_config::config::{parse, Config};
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_strategy::error::StrategyError;
use pt_strategy::strategy::Strategy;

/// R-1008: signals are compared within 1e-12.
const TOL: f64 = 1e-12;
const AGENT: &str = "agent-under-test";
const SIXTY: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("a date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("a symbol")
}

fn config(seeds: &str) -> Config {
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
training_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = {seeds}\nmax_tokens = 512\n"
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

/// A proposal (seed, status, text) for the agent and the session 2024-02-29.
fn put(store: &Store, seed: i64, status: &str, json: Option<&str>) {
    let created_at: DateTime<Utc> = DateTime::parse_from_rfc3339("2024-02-29T22:30:00Z")
        .expect("an instant")
        .with_timezone(&Utc);
    let stored = store
        .put_proposal(&NewProposal {
            agent_id: AGENT,
            session: day(2024, 2, 29),
            seed,
            bundle_sha256: "b",
            status,
            reason: None,
            allocation_json: json,
            allocatable_json: "[]",
            created_at,
        })
        .expect("a proposal is stored");
    assert!(stored);
}

/// `tsmom-v1` signals SPY 1 and TLT -1 on 2024-02-29.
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

fn signals_with_start(store: &Store, cfg: &Config, start: NaiveDate) -> SignalSet {
    StoredAgent::new(store, cfg, AGENT.to_string(), start)
        .expect("a stored agent")
        .signals(&universe(), day(2024, 2, 29), &view())
        .expect("signals")
}

fn signals(store: &Store, cfg: &Config) -> SignalSet {
    signals_with_start(store, cfg, day(2024, 1, 31))
}

fn assert_signals(set: &SignalSet, spy: f64, tlt: f64) {
    assert_eq!(set.asof, day(2024, 2, 29));
    assert!(set.ineligible.is_empty());
    assert_eq!(set.signals.len(), 2);
    assert!((set.signals[&sym("SPY")] - spy).abs() <= TOL);
    assert!((set.signals[&sym("TLT")] - tlt).abs() <= TOL);
}

fn invalid_message(store: &Store, cfg: &Config) -> String {
    let agent = StoredAgent::new(store, cfg, AGENT.to_string(), day(2024, 1, 31)).expect("agent");
    match agent.signals(&universe(), day(2024, 2, 29), &view()) {
        Err(StrategyError::Invalid(m)) => m,
        other => panic!("expected StrategyError::Invalid, got {other:?}"),
    }
}

#[test]
fn an_empty_seed_list_is_refused_by_new() {
    let store = store();
    let mut cfg = config("[1, 2]");
    cfg.model.seeds.clear();
    let result = StoredAgent::new(&store, &cfg, AGENT.to_string(), day(2024, 1, 31));
    assert!(matches!(result, Err(AgentError::Invalid(_))), "{result:?}");
}

#[test]
fn a_first_seed_that_does_not_fit_i64_is_refused_by_new() {
    let store = store();
    let mut cfg = config("[1, 2]");
    cfg.model.seeds[0] = u64::MAX;
    let result = StoredAgent::new(&store, &cfg, AGENT.to_string(), day(2024, 1, 31));
    assert!(matches!(result, Err(AgentError::Invalid(_))), "{result:?}");
}

#[test]
fn a_store_without_a_stored_session_is_refused_by_new() {
    let store = Store::open_in_memory().expect("a store");
    let cfg = config("[1, 2]");
    let result = StoredAgent::new(&store, &cfg, AGENT.to_string(), day(2024, 1, 31));
    assert!(matches!(result, Err(AgentError::Store(_))), "{result:?}");
}

#[test]
fn the_first_seed_is_primary_even_when_it_is_not_the_smallest() {
    let (store, cfg) = (store(), config("[2, 1]"));
    put(&store, 2, "valid", Some(SIXTY));
    let agent = StoredAgent::new(&store, &cfg, AGENT.to_string(), day(2024, 1, 31)).expect("agent");
    assert_eq!(agent.params_canonical(), "seed=2");
    assert_signals(&signals(&store, &cfg), 0.6, -0.6);
}

#[test]
fn a_proposal_of_the_second_seed_alone_gives_all_zero() {
    let (store, cfg) = (store(), config("[2, 1]"));
    put(&store, 1, "valid", Some(SIXTY));
    assert_signals(&signals(&store, &cfg), 0.0, 0.0);
}

#[test]
fn start_is_not_read() {
    let (store, cfg) = (store(), config("[1, 2]"));
    put(&store, 1, "valid", Some(SIXTY));
    let late = signals_with_start(&store, &cfg, day(2024, 1, 31));
    let early = signals_with_start(&store, &cfg, day(1999, 1, 4));
    assert_signals(&late, 0.6, -0.6);
    assert_eq!(early.asof, late.asof);
    assert_eq!(early.ineligible, late.ineligible);
    assert_eq!(
        early.signals.keys().collect::<Vec<_>>(),
        late.signals.keys().collect::<Vec<_>>()
    );
    assert_signals(&early, 0.6, -0.6);
}

#[test]
fn an_all_cash_allocation_gives_all_zero() {
    let (store, cfg) = (store(), config("[1, 2]"));
    put(&store, 1, "valid", Some(r#"{"allocation":{},"cash":"1"}"#));
    assert_signals(&signals(&store, &cfg), 0.0, 0.0);
}

#[test]
fn a_weight_of_zero_with_cash_one_gives_all_zero() {
    let (store, cfg) = (store(), config("[1, 2]"));
    put(
        &store,
        1,
        "valid",
        Some(r#"{"allocation":{"tsmom-v1":"0"},"cash":"1"}"#),
    );
    assert_signals(&signals(&store, &cfg), 0.0, 0.0);
}

#[test]
fn a_valid_proposal_without_an_allocation_text_gives_all_zero() {
    let (store, cfg) = (store(), config("[1, 2]"));
    put(&store, 1, "valid", None);
    assert_signals(&signals(&store, &cfg), 0.0, 0.0);
}

#[test]
fn a_stored_text_whose_sum_is_not_one_is_invalid_with_the_prefix() {
    let (store, cfg) = (store(), config("[1, 2]"));
    put(
        &store,
        1,
        "valid",
        Some(r#"{"allocation":{"tsmom-v1":"0.5"},"cash":"0.4"}"#),
    );
    assert!(invalid_message(&store, &cfg).starts_with("stored allocation: "));
}

#[test]
fn a_stored_text_that_is_not_json_is_invalid_with_the_prefix() {
    let (store, cfg) = (store(), config("[1, 2]"));
    put(&store, 1, "valid", Some("not json"));
    assert!(invalid_message(&store, &cfg).starts_with("stored allocation: "));
}

#[test]
fn a_weight_of_four_decimals_is_signalled_exactly() {
    let (store, cfg) = (store(), config("[1, 2]"));
    put(
        &store,
        1,
        "valid",
        Some(r#"{"allocation":{"tsmom-v1":"0.3333"},"cash":"0.6667"}"#),
    );
    assert_signals(&signals(&store, &cfg), 0.3333, -0.3333);
}
