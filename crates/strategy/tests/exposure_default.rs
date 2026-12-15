//! R-1042: `Strategy::exposure` is a provided method that returns 1 for every
//! date, and no strategy of `pt-strategy` overrides it (D-349, Arch 6.5
//! "Exposure, exact").

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{build, ToolContext, ToolParams, IDS};
use pt_strategy::strategy::Strategy;
use rust_decimal::Decimal;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::Arc;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

/// A strategy that implements the three required methods only.
struct Plain;

impl Strategy for Plain {
    fn id(&self) -> &str {
        "plain-v1"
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
            signals: BTreeMap::new(),
            ineligible: BTreeMap::new(),
        })
    }
}

fn ctx() -> ToolContext {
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
        risk_free: sym("R"),
        tsmom_lookbacks: vec![1],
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

#[test]
fn a_strategy_without_an_override_has_exposure_one_on_each_date() {
    // R-1042 (1), D-349: a session, a session long ago, and a Saturday.
    let s = Plain;
    for date in [d(1999, 1, 4), d(2024, 2, 29), d(2024, 3, 2)] {
        assert_eq!(s.exposure(date), Ok(Decimal::ONE), "date {date}");
    }
}

#[test]
fn a_strategy_without_an_override_has_exposure_one_through_dyn() {
    // R-1042 (1), D-349
    let s = Plain;
    let dynamic: &dyn Strategy = &s;
    for date in [d(1999, 1, 4), d(2024, 2, 29), d(2024, 3, 2)] {
        assert_eq!(dynamic.exposure(date), Ok(Decimal::ONE), "date {date}");
    }
}

#[test]
fn the_default_exposure_keeps_the_scale_of_one() {
    // R-1042 (1), D-349: exposure 1 must leave a weight with its scale.
    assert_eq!(Plain.exposure(d(2024, 2, 29)).map(|e| e.scale()), Ok(0));
}

#[test]
fn every_registry_strategy_has_exposure_one() {
    // R-1042 (2), D-349: sixteen IDs, none overrides the method.
    assert_eq!(IDS.len(), 16);
    let c = ctx();
    for id in IDS {
        let s = build(id, &c).unwrap_or_else(|e| panic!("build {id} failed: {e}"));
        assert_eq!(s.exposure(d(2024, 2, 29)), Ok(Decimal::ONE), "id {id}");
    }
}
