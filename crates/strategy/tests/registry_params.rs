//! R-824: `registry::build` returns a strategy with the `id` and the
//! `params_canonical` of its type (D-140, S155-D06).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_strategy::benchmark::LongOnly;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{build, ToolContext, ToolParams, IDS};
use pt_strategy::strategy::Strategy;
use pt_strategy::tsmom::{Tsmom, TsmomParams};
use std::collections::BTreeSet;
use std::sync::Arc;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn calendar() -> Arc<TradingCalendar> {
    Arc::new(
        TradingCalendar::new(vec![d(2024, 1, 31), d(2024, 2, 29)]).expect("ascending sessions"),
    )
}

fn ctx(etfs: &[&str], stocks: &[&str]) -> ToolContext {
    ToolContext {
        calendar: calendar(),
        risk_free: sym("R"),
        tsmom_lookbacks: vec![1, 3, 12],
        etfs: etfs.iter().map(|s| sym(s)).collect(),
        stocks: stocks.iter().map(|s| sym(s)).collect(),
        financial: BTreeSet::new(),
        vol: VolParams {
            com_days: 60.0,
            annualization: 261.0,
            min_obs: 2,
            max_obs: 100,
        },
        params: ToolParams::default(),
    }
}

fn params_of(id: &str, c: &ToolContext) -> String {
    build(id, c).expect("known id").params_canonical()
}

#[test]
fn default_tool_params_give_the_canonical_strings_of_each_type() {
    let c = ctx(&["A", "B"], &["S1", "S2"]);
    let expected = [
        ("trend-ema-v1", "alpha=0.2;months=36"),
        ("pairs-ggr-v1", "pairs=20;entry_sigmas=2"),
        ("sestm-v1", "long_short=50"),
        ("sma10-v1", "months=10"),
        ("xsmom-v1", "from_month=12;to_month=2"),
        ("erc-v1", ""),
        ("gpa-v1", ""),
        ("lazy-prices-v1", ""),
        ("alpha101-006-v1", ""),
        ("alpha101-009-v1", ""),
        ("alpha101-012-v1", ""),
        ("alpha101-023-v1", ""),
        ("alpha101-101-v1", ""),
    ];
    for (id, want) in expected {
        assert_eq!(params_of(id, &c), want, "params of {id}");
    }
}

#[test]
fn tsmom_and_long_only_give_what_their_types_give() {
    let c = ctx(&["A", "B"], &["S1"]);
    let tsmom = Tsmom::new(
        TsmomParams {
            lookback_months: c.tsmom_lookbacks.clone(),
            risk_free_symbol: c.risk_free.clone(),
        },
        c.calendar.clone(),
    );
    let long_only = LongOnly::new(c.calendar.clone());
    assert_eq!(params_of("tsmom-v1", &c), tsmom.params_canonical());
    assert_eq!(
        params_of("tsmom-v1", &c),
        "lookback_months=1,3,12;risk_free=R"
    );
    assert_eq!(
        params_of("bh-volscaled-v1", &c),
        long_only.params_canonical()
    );
    assert_eq!(params_of("bh-volscaled-v1", &c), "");
}

#[test]
fn built_strategy_id_matches_its_registry_id() {
    let c = ctx(&["A"], &["S1"]);
    for id in IDS {
        assert_eq!(build(id, &c).expect("known id").id(), id);
    }
}

#[test]
fn canonical_strings_do_not_depend_on_the_universe_sets() {
    let full = ctx(&["A", "B"], &["S1", "S2"]);
    let empty = ctx(&[], &[]);
    for id in IDS {
        assert_eq!(
            params_of(id, &full),
            params_of(id, &empty),
            "params of {id}"
        );
    }
}

#[test]
fn non_default_tool_params_show_in_the_canonical_strings() {
    let mut c = ctx(&["A"], &["S1"]);
    c.params = ToolParams {
        trend_ema_alpha: 0.5,
        trend_ema_months: 12,
        pairs_count: 7,
        pairs_entry_sigmas: 1.5,
        sestm_long_short: 9,
    };
    assert_eq!(params_of("trend-ema-v1", &c), "alpha=0.5;months=12");
    assert_eq!(params_of("pairs-ggr-v1", &c), "pairs=7;entry_sigmas=1.5");
    assert_eq!(params_of("sestm-v1", &c), "long_short=9");
}

#[test]
fn unknown_id_gives_invalid_and_no_params() {
    let c = ctx(&["A"], &["S1"]);
    let err = build("nope", &c).err().expect("unknown id is refused");
    assert!(matches!(err, StrategyError::Invalid(_)));
    assert_eq!(
        err.to_string(),
        "invalid strategy input: unknown strategy \"nope\""
    );
}
