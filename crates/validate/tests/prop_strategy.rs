//! Properties of the strategy (R-617), through `common::prop::runner()`: the EWMA weights
//! sum to 1 and do not increase, and closes after `asof` never reach the signals or the
//! risk estimates (card items S2-F02 and S2-C01 for the weighting of ex ante volatility).

mod common;

use std::cell::Cell;
use std::collections::BTreeMap;
use std::sync::Arc;

use chrono::{Datelike, Duration, NaiveDate, Weekday};
use proptest::prelude::*;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::estimate::{estimate_risk, VolParams};
use pt_strategy::strategy::Strategy as _;
use pt_strategy::tsmom::{Tsmom, TsmomParams};
use pt_strategy::vol::ewma_weights;

const SESSIONS: usize = 300;
/// The risk-free symbol first, then the three traded symbols.
const NAMES: [&str; 4] = ["RFR", "AAA", "BBB", "CCC"];
/// R-617: the EWMA weights sum to 1 within this tolerance.
const WEIGHT_SUM_TOL: f64 = 1e-12;

fn sym(s: &str) -> Symbol {
    Symbol::new(s).unwrap()
}

fn sessions() -> Vec<NaiveDate> {
    let start = NaiveDate::from_ymd_opt(2023, 1, 2).unwrap();
    (0i64..)
        .map(|k| start + Duration::days(k))
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .take(SESSIONS)
        .collect()
}

// R-617: for n in 1 to 600 and com in [1, 120] the weights sum to 1 within 1e-12.
#[test]
fn ewma_weights_sum_to_one_within_1e_12() {
    let long = Cell::new(0usize);
    common::prop::runner()
        .run(&(1usize..=600, 1.0f64..=120.0), |(n, com)| {
            let w = ewma_weights(n, com);
            prop_assert_eq!(w.len(), n);
            let sum: f64 = w.iter().sum();
            prop_assert!(
                (sum - 1.0).abs() <= WEIGHT_SUM_TOL,
                "n {} com {} sum {}",
                n,
                com,
                sum
            );
            long.set(long.get() + usize::from(n >= 2));
            Ok(())
        })
        .unwrap();
    assert!(long.get() > 0, "no case had more than one weight");
}

// R-617: the weights are non-increasing.
#[test]
fn ewma_weights_are_non_increasing() {
    let long = Cell::new(0usize);
    common::prop::runner()
        .run(&(1usize..=600, 1.0f64..=120.0), |(n, com)| {
            let w = ewma_weights(n, com);
            prop_assert!(
                w.windows(2).all(|p| p[1] <= p[0]),
                "n {} com {} weights increase",
                n,
                com
            );
            long.set(long.get() + usize::from(n >= 2));
            Ok(())
        })
        .unwrap();
    assert!(long.get() > 0, "no case had more than one weight");
}

fn series() -> impl Strategy<Value = Vec<Vec<f64>>> {
    prop::collection::vec(prop::collection::vec(50.0f64..150.0, SESSIONS), 4)
}

/// A view of every symbol: `base` through index `asof_idx`, then `tail` after it.
fn view(base: &[Vec<f64>], tail: &[Vec<f64>], dates: &[NaiveDate], asof_idx: usize) -> MemoryView {
    let mut v = MemoryView::new();
    NAMES.iter().enumerate().for_each(|(s, name)| {
        dates.iter().enumerate().for_each(|(i, date)| {
            let close = if i <= asof_idx {
                base[s][i]
            } else {
                tail[s][i]
            };
            v.push_adj_close(&sym(name), *date, close);
        });
    });
    v
}

/// The R-617 "equal" check for a map of f64: the same keys in the same order and, for
/// every value, the same bits. Bits rather than a tolerance, so the check stays exact and
/// a NaN equals itself.
fn same_bits<K: Ord>(a: &BTreeMap<K, f64>, b: &BTreeMap<K, f64>) -> bool {
    a.len() == b.len()
        && a.iter()
            .zip(b)
            .all(|((ka, va), (kb, vb))| ka == kb && va.to_bits() == vb.to_bits())
}

// R-617: changing every close after `asof` (any asof after session 280) leaves
// `Tsmom::signals` and `estimate_risk` at `asof` equal.
#[test]
fn signals_and_risk_at_asof_ignore_closes_after_asof() {
    let dates = sessions();
    let calendar = Arc::new(TradingCalendar::new(dates.clone()).unwrap());
    let tsmom = Tsmom::new(
        TsmomParams {
            lookback_months: vec![1, 3],
            risk_free_symbol: sym("RFR"),
        },
        calendar,
    );
    let params = VolParams {
        com_days: 60.0,
        annualization: 261.0,
        min_obs: 20,
        max_obs: 250,
    };
    let universe: Vec<Symbol> = NAMES[1..].iter().map(|n| sym(n)).collect();
    let with_signals = Cell::new(0usize);
    let with_vols = Cell::new(0usize);
    let with_later = Cell::new(0usize);
    common::prop::runner()
        .run(
            &(281usize..SESSIONS, series(), series()),
            |(asof_idx, base, alt)| {
                let asof = dates[asof_idx];
                let one = view(&base, &alt, &dates, asof_idx);
                let two = view(&base, &base, &dates, asof_idx);
                let s1 = tsmom.signals(&universe, asof, &one);
                let s2 = tsmom.signals(&universe, asof, &two);
                prop_assert!(s1.is_ok(), "signals failed: {:?}", s1);
                prop_assert!(s2.is_ok(), "signals failed: {:?}", s2);
                let (s1, s2) = (s1.unwrap(), s2.unwrap());
                prop_assert_eq!(s1.asof, s2.asof);
                prop_assert!(
                    same_bits(&s1.signals, &s2.signals),
                    "signals {:?} vs {:?}",
                    s1.signals,
                    s2.signals
                );
                prop_assert_eq!(&s1.ineligible, &s2.ineligible);
                let r1 = estimate_risk(&universe, asof, &one, &params);
                let r2 = estimate_risk(&universe, asof, &two, &params);
                prop_assert_eq!(r1.asof, r2.asof);
                prop_assert!(
                    same_bits(&r1.vols, &r2.vols),
                    "vols {:?} vs {:?}",
                    r1.vols,
                    r2.vols
                );
                prop_assert!(
                    same_bits(&r1.cov, &r2.cov),
                    "cov {:?} vs {:?}",
                    r1.cov,
                    r2.cov
                );
                prop_assert_eq!(&r1.ineligible, &r2.ineligible);
                with_signals.set(with_signals.get() + usize::from(!s1.signals.is_empty()));
                with_vols.set(with_vols.get() + usize::from(!r1.vols.is_empty()));
                with_later.set(with_later.get() + usize::from(asof_idx + 1 < SESSIONS));
                Ok(())
            },
        )
        .unwrap();
    assert!(with_signals.get() > 0, "no case produced a signal");
    assert!(with_vols.get() > 0, "no case produced a volatility");
    assert!(with_later.get() > 0, "no case had closes after asof");
}
