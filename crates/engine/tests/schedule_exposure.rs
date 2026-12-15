//! K36 (R-1045; D-349): `weights_schedule` scales each rebalance by the
//! exposure at its signal date, with the refusals of `decide`.

mod common;

use chrono::{Datelike, NaiveDate, Weekday};
use common::*;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::schedule::Rebalance;
use pt_core::cost::CostSpec;
use pt_core::money::round6;
use pt_core::signal::SignalSet;
use pt_core::types::{Symbol, Weights};
use pt_core::view::{HistoryView, MemoryView};
use pt_engine::decision::DecisionParams;
use pt_engine::error::EngineError;
use pt_engine::schedule::{run_backtest, weights_schedule};
use pt_engine::simulate::{SimConfig, SimResult};
use pt_portfolio::weights::SizingParams;
use pt_risk::pretrade::RiskLimits;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::strategy::Strategy;
use rust_decimal::Decimal;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet};
use std::str::FromStr;

const SYMBOLS: [&str; 5] = ["A", "B", "C", "D", "E"];
const SESSIONS: usize = 400;
const REFUSED: &str = "exposure 1.5 is outside 0 to 1";

type ExposureFn = Box<dyn Fn(NaiveDate) -> Result<Decimal, StrategyError>>;

fn dd(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

struct Scripted(ExposureFn, RefCell<Vec<NaiveDate>>);

fn scripted(f: impl Fn(NaiveDate) -> Result<Decimal, StrategyError> + 'static) -> Scripted {
    Scripted(Box::new(f), RefCell::new(Vec::new()))
}

fn constant(x: &str) -> Scripted {
    let x = dd(x);
    scripted(move |_| Ok(x))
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
        u: &[Symbol],
        a: NaiveDate,
        v: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        Plain.signals(u, a, v)
    }
    fn exposure(&self, asof: NaiveDate) -> Result<Decimal, StrategyError> {
        self.1.borrow_mut().push(asof);
        (self.0)(asof)
    }
}

struct Plain;

impl Strategy for Plain {
    fn id(&self) -> &str {
        "plain"
    }
    fn params_canonical(&self) -> String {
        String::new()
    }
    fn signals(
        &self,
        u: &[Symbol],
        asof: NaiveDate,
        _: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        Ok(SignalSet {
            asof,
            signals: u.iter().map(|s| (s.clone(), 1.0)).collect(),
            ineligible: BTreeMap::new(),
        })
    }
}

fn params() -> DecisionParams {
    DecisionParams {
        vol: VolParams {
            com_days: 20.0,
            annualization: 261.0,
            min_obs: 10,
            max_obs: 60,
        },
        sizing: SizingParams {
            target_vol: 0.10,
            max_weight: 0.2,
            max_gross: 1.0,
        },
        limits: RiskLimits {
            max_order_notional: dec(1_000_000),
            max_weight: dd("0.2"),
            max_gross: dec(1),
            daily_loss_limit: dd("0.03"),
            max_drawdown: dd("0.15"),
        },
    }
}

struct Setup {
    v: MemoryView,
    cal: TradingCalendar,
    universe: Vec<Symbol>,
    shortable: BTreeSet<Symbol>,
    cfg: SimConfig,
    schedule: Vec<Rebalance>,
}

/// Seeded synthetic prices: a linear congruential walk per symbol.
fn setup() -> Setup {
    let dates: Vec<NaiveDate> = std::iter::successors(Some(d(2022, 1, 3)), |x| x.succ_opt())
        .filter(|x| !matches!(x.weekday(), Weekday::Sat | Weekday::Sun))
        .take(SESSIONS)
        .collect();
    let mut v = MemoryView::new();
    let mut state: u64 = 12345;
    for (k, s) in SYMBOLS.iter().enumerate() {
        let mut px: i64 = 100 + 10 * k as i64;
        for date in &dates {
            state = state
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            let open = px;
            px = (px + ((state >> 33) % 5) as i64 - 2).max(20);
            v.push_exec(bar(s, *date, open, px));
            v.push_adj_close(&sym(s), *date, px as f64);
        }
    }
    let universe: Vec<Symbol> = SYMBOLS.iter().map(|s| sym(s)).collect();
    Setup {
        v,
        cal: TradingCalendar::new(dates.clone()).unwrap(),
        shortable: universe.iter().cloned().collect(),
        cfg: SimConfig {
            start: dates[0],
            end: dates[SESSIONS - 1],
            initial_capital: dec(1_000_000),
            cost: CostSpec::zero(),
            limits: params().limits,
            universe: universe.clone(),
        },
        schedule: (30..SESSIONS - 1)
            .step_by(21)
            .map(|i| Rebalance {
                signal_date: dates[i],
                trade_date: dates[i + 1],
            })
            .collect(),
        universe,
    }
}

impl Setup {
    fn weights(&self, st: &dyn Strategy) -> Result<BTreeMap<NaiveDate, Weights>, EngineError> {
        let (u, sh, v) = (&self.universe, &self.shortable, &self.v);
        weights_schedule(&self.schedule, u, sh, st, v, &params())
    }
    fn backtest(&self, st: &dyn Strategy) -> Result<SimResult, EngineError> {
        let (sc, sh, v) = (&self.schedule, &self.shortable, &self.v);
        run_backtest(&self.cfg, sc, sh, st, v, &self.cal, &params())
    }
    fn signal_dates(&self) -> Vec<NaiveDate> {
        self.schedule.iter().map(|r| r.signal_date).collect()
    }
}

/// Exposure 1 on every signal date but the second, where it is `v`.
fn on_second(s: &Setup, v: Result<Decimal, StrategyError>) -> Scripted {
    let second = s.schedule[1].signal_date;
    scripted(move |x| {
        if x == second {
            v.clone()
        } else {
            Ok(Decimal::ONE)
        }
    })
}

#[test]
fn half_exposure_on_the_first_signal_date_scales_only_the_first_trade_date() {
    // R-1045 (1)
    let s = setup();
    let w = s.weights(&Plain).unwrap();
    let (first, trade) = (s.schedule[0].signal_date, s.schedule[0].trade_date);
    let strat = scripted(move |x| Ok(if x == first { dd("0.5") } else { Decimal::ONE }));
    let got = s.weights(&strat).unwrap();
    let scaled: Weights = w[&trade]
        .iter()
        .map(|(k, v)| (k.clone(), round6(*v * dd("0.5"))))
        .collect();
    assert_eq!(got[&trade], scaled);
    assert!(scaled.values().any(|v| !v.is_zero()));
    assert_eq!(got.len(), w.len());
    let same = |k: &NaiveDate| got[k] == w[k];
    assert!(w.keys().filter(|k| **k != trade).all(same));
    assert_eq!(*strat.1.borrow(), s.signal_dates());
}

#[test]
fn exposure_one_override_gives_the_map_and_the_result_of_the_default() {
    // R-1045 (2)
    let s = setup();
    let one = constant("1");
    assert_eq!(s.weights(&one).unwrap(), s.weights(&Plain).unwrap());
    let without = s.backtest(&Plain).unwrap();
    assert!(!without.fills.is_empty(), "the schedule must trade");
    assert!(s.backtest(&one).unwrap() == without);
}

#[test]
fn exposure_zero_on_every_date_gives_zero_weights_and_no_fill() {
    // R-1045 (3)
    let s = setup();
    let got = s.weights(&constant("0")).unwrap();
    assert_eq!(got.len(), s.schedule.len());
    assert!(got
        .values()
        .all(|w| !w.is_empty() && w.values().all(|v| *v == Decimal::ZERO)));
    let res = s.backtest(&constant("0")).unwrap();
    assert!(res.fills.is_empty());
    assert_eq!((res.traded_notional, res.cost_total), (dec(0), dec(0)));
    let flat = |(_, e): &(NaiveDate, Decimal)| *e == dec(1_000_000);
    assert!(res.equity.len() == SESSIONS && res.equity.iter().all(flat));
}

#[test]
fn half_exposure_on_every_date_trades_less_than_full_exposure() {
    // R-1045 (4)
    let s = setup();
    let full = s.backtest(&Plain).unwrap();
    let half = s.backtest(&constant("0.5")).unwrap();
    assert!(half.traded_notional > Decimal::ZERO);
    assert!(half.traded_notional < full.traded_notional);
}

#[test]
fn exposure_above_one_on_the_second_signal_date_is_refused_with_no_map() {
    // R-1045 (5)
    let s = setup();
    let strat = on_second(&s, Ok(dd("1.5")));
    match s.weights(&strat) {
        Err(EngineError::Invalid(t)) => assert_eq!(t, REFUSED),
        other => panic!("expected Invalid, got {other:?}"),
    }
    assert_eq!(*strat.1.borrow(), s.signal_dates()[..2]); // the first error ends the call
    match s.backtest(&on_second(&s, Ok(dd("1.5")))) {
        Err(EngineError::Invalid(t)) => assert_eq!(t, REFUSED),
        other => panic!("expected Invalid, got {other:?}"),
    }
}

#[test]
fn exposure_error_on_the_second_signal_date_is_a_strategy_error() {
    // R-1045 (6)
    let s = setup();
    let strat = on_second(&s, Err(StrategyError::Invalid("x".into())));
    let r = s.weights(&strat);
    assert!(
        matches!(&r, Err(EngineError::Strategy(StrategyError::Invalid(m))) if m == "x"),
        "got {r:?}"
    );
    assert_eq!(*strat.1.borrow(), s.signal_dates()[..2]); // the first error ends the call
    let b = s.backtest(&on_second(&s, Err(StrategyError::Invalid("x".into()))));
    assert!(
        matches!(&b, Err(EngineError::Strategy(StrategyError::Invalid(m))) if m == "x"),
        "got {b:?}"
    );
}

#[test]
fn empty_schedule_gives_an_empty_map_and_asks_no_exposure() {
    // R-1045 (7)
    let s = setup();
    let strat = constant("0.5");
    let got = weights_schedule(&[], &s.universe, &s.shortable, &strat, &s.v, &params());
    assert!(got.unwrap().is_empty());
    assert!(strat.1.borrow().is_empty());
}
