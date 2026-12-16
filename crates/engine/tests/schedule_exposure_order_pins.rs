//! K37 (R-1060; D-349): `weights_schedule` asks each rebalance for its
//! signals, then its exposure, and the first error ends the call.

mod common;

use chrono::{Datelike, NaiveDate, Weekday};
use common::*;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::schedule::Rebalance;
use pt_core::cost::CostSpec;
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

type Log = Vec<(&'static str, NaiveDate)>;

fn dd(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap()
}

/// Signals 1.0 for every symbol; logs each call; fails signals at `fail_at`;
/// exposure is 1.5 at `high_at` and 1 elsewhere.
#[derive(Debug)]
struct Logging {
    log: RefCell<Log>,
    fail_at: Option<NaiveDate>,
    high_at: Option<NaiveDate>,
}

fn logging(fail_at: Option<NaiveDate>, high_at: Option<NaiveDate>) -> Logging {
    Logging {
        log: RefCell::new(Vec::new()),
        fail_at,
        high_at,
    }
}

impl Strategy for Logging {
    fn id(&self) -> &str {
        "logging"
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
        self.log.borrow_mut().push(("signals", asof));
        if self.fail_at == Some(asof) {
            return Err(StrategyError::NotASession(asof));
        }
        Ok(SignalSet {
            asof,
            signals: u.iter().map(|s| (s.clone(), 1.0)).collect(),
            ineligible: BTreeMap::new(),
        })
    }
    fn exposure(&self, asof: NaiveDate) -> Result<Decimal, StrategyError> {
        self.log.borrow_mut().push(("exposure", asof));
        Ok(if self.high_at == Some(asof) {
            dd("1.5")
        } else {
            Decimal::ONE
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
    /// The signal date of rebalance `k`, from 1.
    fn signal_date(&self, k: usize) -> NaiveDate {
        self.schedule[k - 1].signal_date
    }
}

fn not_a_session(r: Result<impl std::fmt::Debug, EngineError>, want: NaiveDate) {
    match r {
        Err(EngineError::Strategy(StrategyError::NotASession(got))) => assert_eq!(got, want),
        other => panic!("expected NotASession({want}), got {other:?}"),
    }
}

#[test]
fn every_rebalance_asks_signals_then_exposure_in_schedule_order() {
    // R-1060 (1)
    let s = setup();
    let strat = logging(None, None);
    let got = s.weights(&strat).unwrap();
    assert_eq!(got.len(), s.schedule.len());
    let want: Log = s
        .schedule
        .iter()
        .flat_map(|r| [("signals", r.signal_date), ("exposure", r.signal_date)])
        .collect();
    assert!(want.len() > 4);
    assert_eq!(*strat.log.borrow(), want);
}

#[test]
fn failed_signals_end_the_call_before_exposure_is_asked() {
    // R-1060 (2)
    let s = setup();
    let (d1, d2) = (s.signal_date(1), s.signal_date(2));
    let strat = logging(Some(d2), Some(d2));
    not_a_session(s.weights(&strat), d2);
    let want: Log = vec![("signals", d1), ("exposure", d1), ("signals", d2)];
    assert_eq!(*strat.log.borrow(), want);
}

#[test]
fn refused_exposure_on_the_first_rebalance_ends_the_call_after_its_exposure() {
    // R-1060 (3)
    let s = setup();
    let d1 = s.signal_date(1);
    let strat = logging(None, Some(d1));
    match s.weights(&strat) {
        Err(EngineError::Invalid(t)) => assert_eq!(t, REFUSED),
        other => panic!("expected Invalid, got {other:?}"),
    }
    let want: Log = vec![("signals", d1), ("exposure", d1)];
    assert_eq!(*strat.log.borrow(), want);
}

#[test]
fn run_backtest_returns_the_signals_error_of_the_second_rebalance() {
    // R-1060 (4)
    let s = setup();
    let d2 = s.signal_date(2);
    not_a_session(s.backtest(&logging(Some(d2), Some(d2))), d2);
}
