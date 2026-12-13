//! R-948: `registry::build` gives `tsmom-combo-v1` the `params_canonical` of
//! the fixed lookbacks 1, 3, 12 with the risk-free symbol of the context
//! (D-245, D-210, S5-F02; card research-trend).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_strategy::combo::TsmomCombo;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{build, ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn ctx(risk_free: &str, lookbacks: &[u32]) -> ToolContext {
    ToolContext {
        calendar: Arc::new(
            TradingCalendar::new(vec![
                d(2024, 1, 31),
                d(2024, 2, 29),
                d(2024, 3, 28),
                d(2024, 4, 1),
            ])
            .expect("ascending sessions"),
        ),
        risk_free: sym(risk_free),
        tsmom_lookbacks: lookbacks.to_vec(),
        etfs: ["A", "B", "C"].iter().map(|s| sym(s)).collect(),
        stocks: ["S1", "S2"].iter().map(|s| sym(s)).collect(),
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

fn text_of(id: &str, c: &ToolContext) -> String {
    build(id, c).expect("known id").params_canonical()
}

#[test]
fn combo_text_ignores_every_lookback_list_of_the_context() {
    let lists: [&[u32]; 5] = [&[1], &[6], &[1, 3, 12], &[12, 3, 1], &[]];
    for lookbacks in lists {
        let c = ctx("R", lookbacks);
        assert_eq!(
            text_of("tsmom-combo-v1", &c),
            "lookback_months=1,3,12;risk_free=R",
            "lookbacks {lookbacks:?}"
        );
    }
}

#[test]
fn combo_text_carries_the_risk_free_symbol_of_the_context() {
    let c = ctx("BIL", &[6]);
    assert_eq!(
        text_of("tsmom-combo-v1", &c),
        "lookback_months=1,3,12;risk_free=BIL"
    );
}

#[test]
fn combo_and_tsmom_texts_are_equal_at_the_combo_lookbacks() {
    let c = ctx("R", &[1, 3, 12]);
    assert_eq!(build("tsmom-v1", &c).expect("known id").id(), "tsmom-v1");
    assert_eq!(
        build("tsmom-combo-v1", &c).expect("known id").id(),
        "tsmom-combo-v1"
    );
    assert_eq!(text_of("tsmom-v1", &c), text_of("tsmom-combo-v1", &c));
}

#[test]
fn combo_and_tsmom_texts_differ_at_another_lookback() {
    let c = ctx("R", &[6]);
    assert_eq!(text_of("tsmom-v1", &c), "lookback_months=6;risk_free=R");
    assert_eq!(
        text_of("tsmom-combo-v1", &c),
        "lookback_months=1,3,12;risk_free=R"
    );
}

#[test]
fn direct_combo_text_equals_the_built_text() {
    let c = ctx("R", &[6]);
    assert_eq!(
        TsmomCombo::new(&c).params_canonical(),
        text_of("tsmom-combo-v1", &c)
    );
}
