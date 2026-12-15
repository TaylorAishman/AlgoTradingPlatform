//! K34 (R-1043; D-349, D-126): `decide` scales each sized weight by the
//! exposure of the strategy at the signal date and rounds to six places.

mod common;

use common::*;
use pt_core::money::Money;
use pt_core::signal::SignalSet;
use pt_core::types::{Positions, Symbol, Weights};
use pt_core::view::{HistoryView, MemoryView};
use pt_engine::decision::{decide, decision_to_json, Decision, DecisionInputs, DecisionParams};
use pt_engine::error::EngineError;
use pt_portfolio::weights::SizingParams;
use pt_risk::pretrade::RiskLimits;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::strategy::Strategy;
use rust_decimal::{Decimal, RoundingStrategy};
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

fn dd(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

/// Signals A 1 and B -1; `exposure` is the stated result, or the trait
/// default when `None`. Each date given to `exposure` is recorded.
struct Exposed {
    exposure: Option<Decimal>,
    asked: RefCell<Vec<chrono::NaiveDate>>,
}

fn with(exposure: Option<Decimal>) -> Exposed {
    Exposed {
        exposure,
        asked: RefCell::new(Vec::new()),
    }
}

impl Strategy for Exposed {
    fn id(&self) -> &str {
        "exposed"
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
        Ok(SignalSet {
            asof,
            signals: BTreeMap::from([(sym("A"), 1.0), (sym("B"), -1.0)]),
            ineligible: BTreeMap::new(),
        })
    }
    fn exposure(&self, asof: chrono::NaiveDate) -> Result<Decimal, StrategyError> {
        self.asked.borrow_mut().push(asof);
        Ok(self.exposure.unwrap_or(Decimal::ONE))
    }
}

/// An override-free strategy: the trait default of `exposure` applies.
struct Plain(Exposed);

impl Strategy for Plain {
    fn id(&self) -> &str {
        self.0.id()
    }
    fn params_canonical(&self) -> String {
        String::new()
    }
    fn signals(
        &self,
        universe: &[Symbol],
        asof: chrono::NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        self.0.signals(universe, asof, view)
    }
}

fn view_without(skip: &[(&str, u32)]) -> MemoryView {
    let mut view = worked_view_without(skip);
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

fn params(target_vol: f64, max_weight: f64) -> DecisionParams {
    DecisionParams {
        vol: VolParams {
            com_days: 60.0,
            annualization: 261.0,
            min_obs: 3,
            max_obs: 10,
        },
        sizing: SizingParams {
            target_vol,
            max_weight,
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

fn run(s: &dyn Strategy, p: &DecisionParams) -> Decision {
    decide(&inputs(), s, &view_without(&[]), p).unwrap()
}

fn scaled(w: &Weights, e: Decimal) -> Weights {
    w.iter()
        .map(|(k, v)| {
            (
                k.clone(),
                (*v * e).round_dp_with_strategy(6, RoundingStrategy::MidpointAwayFromZero),
            )
        })
        .collect()
}

#[test]
fn exposure_half_scales_the_weights_and_is_asked_once_at_the_signal_date() {
    // R-1043 (1)
    let p = params(0.10, 0.5);
    let full = run(&Plain(with(None)), &p);
    let half_strategy = with(Some(dd("0.5")));
    let half = run(&half_strategy, &p);

    assert_eq!(half.weights, scaled(&full.weights, dd("0.5")));
    assert!(full.weights.values().any(|w| !w.is_zero()));
    assert_ne!(half.weights, full.weights);
    assert_eq!(half.signals, full.signals);
    assert_eq!(half.risk, full.risk);
    assert_eq!(
        full.target.keys().collect::<Vec<_>>(),
        half.target.keys().collect::<Vec<_>>()
    );
    full.target.iter().for_each(|(s, f)| {
        assert!((2 * half.target[s] - f).abs() <= 2, "target of {s}");
    });
    assert_eq!(*half_strategy.asked.borrow(), vec![d(2024, 1, 2)]);
}

#[test]
fn exposure_one_leaves_the_decision_and_its_json_unchanged() {
    // R-1043 (2)
    let p = params(0.10, 0.5);
    let full = run(&Plain(with(None)), &p);
    let one = run(&with(Some(Decimal::ONE)), &p);
    assert!(!full.orders.is_empty());
    assert_eq!(one, full);
    assert_eq!(decision_to_json(&one), decision_to_json(&full));
}

#[test]
fn exposure_zero_gives_zero_weights_and_no_order() {
    // R-1043 (3)
    let p = params(0.10, 0.5);
    let full = run(&Plain(with(None)), &p);
    let zero = run(&with(Some(Decimal::ZERO)), &p);
    assert!(!full.orders.is_empty());
    assert_eq!(
        zero.weights.keys().collect::<Vec<_>>(),
        full.weights.keys().collect::<Vec<_>>()
    );
    assert!(zero.weights.values().all(|w| *w == Decimal::ZERO));
    assert!(zero.orders.is_empty());
    assert!(zero.rejected.is_empty());
}

#[test]
fn a_tie_at_the_seventh_place_rounds_away_from_zero_for_both_signs() {
    // R-1043 (4)
    let p = params(100.0, 0.25);
    let full = run(&Plain(with(None)), &p);
    assert_eq!(
        full.weights,
        Weights::from([(sym("A"), dd("0.25")), (sym("B"), dd("-0.25"))])
    );
    let tiny = run(&with(Some(dd("0.000002"))), &p);
    assert_eq!(
        tiny.weights,
        Weights::from([(sym("A"), dd("0.000001")), (sym("B"), dd("-0.000001"))])
    );
    assert!(tiny.orders.is_empty());
}

#[test]
fn exposure_zero_needs_no_reference_close_that_is_missing() {
    // R-1043 (5)
    let p = params(0.10, 0.5);
    let view = view_without(&[("A", 2)]);
    // R-196: a missing reference bar with a nonzero weight is DataNotReady.
    let unscaled = decide(&inputs(), &Plain(with(None)), &view, &p);
    assert_eq!(
        unscaled.unwrap_err(),
        EngineError::DataNotReady {
            symbol: "A".to_string(),
            date: d(2024, 1, 2)
        }
    );
    let zero = decide(&inputs(), &with(Some(Decimal::ZERO)), &view, &p).unwrap();
    assert_eq!(zero.weights.len(), 2);
    assert!(zero.weights.values().all(|w| *w == Decimal::ZERO));
}
