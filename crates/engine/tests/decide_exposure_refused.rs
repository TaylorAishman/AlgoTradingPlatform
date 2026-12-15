//! K35 (R-1044; D-349): `decide` refuses an exposure outside 0 to 1 and
//! passes on an error of `exposure`, after the signals.

mod common;

use common::*;
use pt_core::money::Money;
use pt_core::signal::SignalSet;
use pt_core::types::{Positions, Symbol};
use pt_core::view::{HistoryView, MemoryView};
use pt_engine::decision::{decide, Decision, DecisionInputs, DecisionParams};
use pt_engine::error::EngineError;
use pt_portfolio::weights::SizingParams;
use pt_risk::pretrade::RiskLimits;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::strategy::Strategy;
use rust_decimal::Decimal;
use std::cell::Cell;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

fn dd(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

/// Signals A 1 and B -1 unless `signals_err` is set; `exposure` returns
/// `exposure`. `asked` counts the calls of `exposure`.
struct Scripted {
    signals_err: Option<StrategyError>,
    exposure: Result<Decimal, StrategyError>,
    asked: Cell<u32>,
}

fn scripted(exposure: Result<Decimal, StrategyError>) -> Scripted {
    Scripted {
        signals_err: None,
        exposure,
        asked: Cell::new(0),
    }
}

impl Strategy for Scripted {
    fn id(&self) -> &str {
        "scripted"
    }
    fn params_canonical(&self) -> String {
        String::new()
    }
    fn signals(
        &self,
        _universe: &[Symbol],
        asof: chrono::NaiveDate,
        _view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        match &self.signals_err {
            Some(e) => Err(e.clone()),
            None => Ok(SignalSet {
                asof,
                signals: BTreeMap::from([(sym("A"), 1.0), (sym("B"), -1.0)]),
                ineligible: BTreeMap::new(),
            }),
        }
    }
    fn exposure(&self, _asof: chrono::NaiveDate) -> Result<Decimal, StrategyError> {
        self.asked.set(self.asked.get() + 1);
        self.exposure.clone()
    }
}

fn view() -> MemoryView {
    let mut view = worked_view_without(&[]);
    let a = [100.0, 101.0, 99.0, 102.0, 100.0, 103.0];
    let b = [50.0, 50.5, 49.0, 51.0, 50.0, 50.0];
    let dates = [
        d(2023, 12, 28),
        d(2023, 12, 29),
        d(2023, 12, 30),
        d(2023, 12, 31),
        d(2024, 1, 1),
        d(2024, 1, 2),
    ];
    dates
        .iter()
        .zip(a.iter().zip(b.iter()))
        .for_each(|(date, (pa, pb))| {
            view.push_adj_close(&sym("A"), *date, *pa);
            view.push_adj_close(&sym("B"), *date, *pb);
        });
    view
}

fn params() -> DecisionParams {
    DecisionParams {
        vol: VolParams {
            com_days: 60.0,
            annualization: 261.0,
            min_obs: 3,
            max_obs: 10,
        },
        sizing: SizingParams {
            target_vol: 0.10,
            max_weight: 0.5,
            max_gross: 1.0,
        },
        limits: RiskLimits {
            max_order_notional: dec(1000000),
            max_weight: dd("0.5"),
            max_gross: dec(1),
            daily_loss_limit: dd("0.03"),
            max_drawdown: dd("0.15"),
        },
    }
}

fn inputs() -> DecisionInputs {
    DecisionInputs {
        signal_date: d(2024, 1, 2),
        trade_date: d(2024, 1, 3),
        ref_date: d(2024, 1, 2),
        equity: Money(dec(100000)),
        positions: Positions::new(),
        universe: vec![sym("A"), sym("B")],
        shortable: BTreeSet::from([sym("A"), sym("B")]),
    }
}

fn run(s: &dyn Strategy) -> Result<Decision, EngineError> {
    decide(&inputs(), s, &view(), &params())
}

fn refused(e: &str) -> EngineError {
    EngineError::Invalid(format!("exposure {e} is outside 0 to 1"))
}

#[test]
fn exposure_just_above_one_is_refused_with_the_value_in_the_text() {
    // R-1044 (1)
    let s = scripted(Ok(dd("1.000001")));
    assert_eq!(run(&s).unwrap_err(), refused("1.000001"));
    assert_eq!(s.asked.get(), 1);
}

#[test]
fn a_negative_exposure_is_refused_with_the_value_in_the_text() {
    // R-1044 (1)
    let s = scripted(Ok(dd("-0.1")));
    assert_eq!(run(&s).unwrap_err(), refused("-0.1"));
}

#[test]
fn exposure_two_is_refused_with_the_value_in_the_text() {
    // R-1044 (1)
    let s = scripted(Ok(dec(2)));
    assert_eq!(run(&s).unwrap_err(), refused("2"));
}

#[test]
fn exposure_just_below_zero_is_refused() {
    // R-1044 (1): the lower boundary
    let s = scripted(Ok(dd("-0.000001")));
    assert_eq!(run(&s).unwrap_err(), refused("-0.000001"));
}

#[test]
fn the_boundaries_one_point_zero_and_zero_point_three_zeros_are_accepted() {
    // R-1044 (2)
    let one = run(&scripted(Ok(Decimal::new(10, 1)))).unwrap();
    assert!(one.weights.values().any(|w| !w.is_zero()));
    let zero = run(&scripted(Ok(Decimal::new(0, 3)))).unwrap();
    assert_eq!(zero.weights.len(), 2);
    assert!(zero.weights.values().all(|w| w.is_zero()));
}

#[test]
fn an_error_of_exposure_is_returned_as_a_strategy_error_with_its_text() {
    // R-1044 (3)
    let s = scripted(Err(StrategyError::Invalid("x".into())));
    assert_eq!(
        run(&s).unwrap_err(),
        EngineError::Strategy(StrategyError::Invalid("x".to_string()))
    );
}

#[test]
fn an_error_of_signals_comes_first_and_exposure_is_not_asked() {
    // R-1044 (4)
    let day = d(2024, 1, 2);
    let s = Scripted {
        signals_err: Some(StrategyError::NotASession(day)),
        exposure: Ok(dec(2)),
        asked: Cell::new(0),
    };
    assert_eq!(
        run(&s).unwrap_err(),
        EngineError::Strategy(StrategyError::NotASession(day))
    );
    assert_eq!(s.asked.get(), 0);
}
