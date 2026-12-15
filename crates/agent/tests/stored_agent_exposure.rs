//! R-1046: `StoredAgent::exposure` is 1 minus the cash fraction of the effective allocation of
//! the primary seed at the date, and 1 without one (D-350, D-126, D-129).

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::blend::Blend;
use pt_agent::stored::StoredAgent;
use pt_config::config::{parse, Config};
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{HistoryView, MemoryView};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_strategy::error::StrategyError;
use pt_strategy::strategy::Strategy;
use rust_decimal::Decimal;

const AGENT: &str = "agent-under-test";
const SIXTY: &str = r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("a date")
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

fn config() -> Config {
    parse(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[strategy]\nrisk_free_symbol = \"BIL\"\nlookback_months = [1]\n\n\
[agent]\nenabled = true\ntools = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n\n\
[model]\nendpoint = \"http://127.0.0.1:1\"\nname = \"m\"\n\
weights_sha256 = \"aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa\"\n\
training_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
    )
    .expect("the config parses")
}

fn store() -> Store {
    let store = Store::open_in_memory().expect("a store");
    store
        .put_sessions(&[day(2024, 1, 31), day(2024, 2, 28), day(2024, 2, 29)])
        .expect("sessions");
    store
}

fn put(store: &Store, seed: i64, session: NaiveDate, status: &str, json: Option<&str>) {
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
            allocation_json: json,
            allocatable_json: "[]",
            created_at,
        })
        .expect("a proposal is stored");
    assert!(stored);
}

fn agent<'a>(store: &'a Store, cfg: &'a Config) -> StoredAgent<'a> {
    StoredAgent::new(store, cfg, AGENT.to_string(), day(2024, 1, 31)).expect("a stored agent")
}

/// The exposure at `asof` of the agent over a store holding the proposal (1, 2024-02-29, valid).
fn exposure_of(json: &str, asof: NaiveDate) -> Result<Decimal, StrategyError> {
    let (store, cfg) = (store(), config());
    put(&store, 1, day(2024, 2, 29), "valid", Some(json));
    agent(&store, &cfg).exposure(asof)
}

#[test]
fn exposure_is_one_minus_cash_on_and_after_the_proposal_and_one_before() {
    // R-1046 (1)
    assert_eq!(exposure_of(SIXTY, day(2024, 2, 29)), Ok(dec("0.6")));
    assert_eq!(exposure_of(SIXTY, day(2024, 3, 1)), Ok(dec("0.6")));
    assert_eq!(exposure_of(SIXTY, day(2024, 2, 28)), Ok(Decimal::ONE));
}

#[test]
fn exposure_of_two_tools_and_half_cash_is_one_half() {
    // R-1046 (2)
    let json = r#"{"allocation":{"tsmom-v1":"0.3","bh-volscaled-v1":"0.2"},"cash":"0.5"}"#;
    assert_eq!(exposure_of(json, day(2024, 2, 29)), Ok(dec("0.5")));
}

#[test]
fn exposure_follows_the_cash_at_its_bounds_and_at_a_small_fraction() {
    // R-1046 (3)
    let all_cash = r#"{"allocation":{},"cash":"1"}"#;
    let no_cash = r#"{"allocation":{"tsmom-v1":"1"},"cash":"0"}"#;
    let tiny = r#"{"allocation":{"tsmom-v1":"0.9999"},"cash":"0.0001"}"#;
    assert_eq!(exposure_of(all_cash, day(2024, 2, 29)), Ok(Decimal::ZERO));
    assert_eq!(exposure_of(no_cash, day(2024, 2, 29)), Ok(Decimal::ONE));
    assert_eq!(exposure_of(tiny, day(2024, 2, 29)), Ok(dec("0.9999")));
}

#[test]
fn exposure_is_one_without_a_stored_proposal() {
    // R-1046 (4)
    let (store, cfg) = (store(), config());
    assert_eq!(
        agent(&store, &cfg).exposure(day(2024, 2, 29)),
        Ok(Decimal::ONE)
    );
}

#[test]
fn exposure_is_one_when_only_the_second_seed_has_a_proposal() {
    // R-1046 (4)
    let (store, cfg) = (store(), config());
    put(&store, 2, day(2024, 2, 29), "valid", Some(SIXTY));
    assert_eq!(
        agent(&store, &cfg).exposure(day(2024, 2, 29)),
        Ok(Decimal::ONE)
    );
}

#[test]
fn exposure_is_one_when_the_stored_allocation_is_null() {
    // R-1046 (4): an allocation_json of NULL is no allocation
    let (store, cfg) = (store(), config());
    put(&store, 1, day(2024, 2, 29), "invalid", None);
    assert_eq!(
        agent(&store, &cfg).exposure(day(2024, 2, 29)),
        Ok(Decimal::ONE)
    );
}

#[test]
fn a_later_invalid_row_keeps_the_earlier_allocation_exposure() {
    // R-1046 (5)
    let (store, cfg) = (store(), config());
    put(&store, 1, day(2024, 2, 28), "valid", Some(SIXTY));
    put(&store, 1, day(2024, 2, 29), "invalid", None);
    assert_eq!(
        agent(&store, &cfg).exposure(day(2024, 2, 29)),
        Ok(dec("0.6"))
    );
}

#[test]
fn a_stored_text_that_is_not_json_is_an_invalid_error_with_the_prefix() {
    // R-1046 (6)
    let err = exposure_of("not json", day(2024, 2, 29)).expect_err("a refused text");
    let StrategyError::Invalid(text) = err else {
        panic!("expected StrategyError::Invalid, got {err:?}");
    };
    assert!(text.starts_with("stored allocation: "), "{text}");
}

#[test]
fn an_unknown_tool_id_does_not_stop_the_exposure_but_stops_the_signals() {
    // R-1046 (7)
    let json = r#"{"allocation":{"nope-v1":"0.6"},"cash":"0.4"}"#;
    assert_eq!(exposure_of(json, day(2024, 2, 29)), Ok(dec("0.6")));
    let (store, cfg) = (store(), config());
    put(&store, 1, day(2024, 2, 29), "valid", Some(json));
    let universe = [Symbol::new("SPY").expect("a symbol")];
    let err = agent(&store, &cfg)
        .signals(&universe, day(2024, 2, 29), &MemoryView::new())
        .expect_err("an unknown id is refused");
    assert!(matches!(err, StrategyError::Invalid(_)), "{err:?}");
}

struct Part;

impl Strategy for Part {
    fn id(&self) -> &str {
        "part"
    }
    fn params_canonical(&self) -> String {
        String::new()
    }
    fn signals(
        &self,
        _universe: &[Symbol],
        asof: NaiveDate,
        _view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        Ok(SignalSet {
            asof,
            signals: Default::default(),
            ineligible: Default::default(),
        })
    }
}

#[test]
fn a_blend_of_one_part_has_exposure_one() {
    // R-1046 (8)
    let blend = Blend::new("mix".to_string(), vec![(0.6, Box::new(Part))]);
    assert_eq!(blend.exposure(day(2024, 2, 29)), Ok(Decimal::ONE));
}
