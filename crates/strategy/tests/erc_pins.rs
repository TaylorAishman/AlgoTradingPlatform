//! R-928, R-929: pins of `erc_weights` and `erc-v1` (Arch 6.8 `erc-v1`; D-214, D-146, D-215, D-222).

use std::collections::BTreeSet;
use std::sync::Arc;

use chrono::{Datelike, NaiveDate, Weekday};
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::erc::{erc_weights, Erc};
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;

/// R-928 states 1e-12 for the fallback weights and 1e-8 for converged weights.
const EXACT: f64 = 1e-12;
const TOL: f64 = 1e-8;
/// R-929 states 1e-6 for the signals.
const SIGNAL_TOL: f64 = 1e-6;

fn corr_cov(vols: &[f64], rho: f64) -> Vec<Vec<f64>> {
    (0..vols.len())
        .map(|i| {
            (0..vols.len())
                .map(|j| {
                    if i == j {
                        vols[i] * vols[i]
                    } else {
                        rho * vols[i] * vols[j]
                    }
                })
                .collect()
        })
        .collect()
}

fn assert_weights(actual: &[f64], expected: &[f64], tol: f64) {
    assert_eq!(actual.len(), expected.len(), "{actual:?}");
    for (w, e) in actual.iter().zip(expected) {
        assert!((w - e).abs() < tol, "{actual:?} vs {expected:?}");
    }
}

#[test]
fn empty_matrix_gives_no_weights_and_converges() {
    // R-928, D-214: erc_weights(&[]).
    let r = erc_weights(&[]);
    assert!(r.weights.is_empty());
    assert!(r.converged);
}

#[test]
fn two_rows_of_three_fall_back_to_inverse_volatility_with_two_weights() {
    // R-928, D-146: diagonal 1 and 4 give volatilities 1 and 2, weights 2/3 and 1/3.
    let r = erc_weights(&[vec![1.0, 0.0, 0.0], vec![0.0, 4.0, 0.0]]);
    assert_weights(&r.weights, &[2.0 / 3.0, 1.0 / 3.0], EXACT);
    assert!(!r.converged);
}

#[test]
fn rows_of_unequal_length_fall_back_to_inverse_volatility() {
    // R-928, D-146: [[1], [0, 4]] gives the same result as the non-square case.
    let r = erc_weights(&[vec![1.0], vec![0.0, 4.0]]);
    assert_weights(&r.weights, &[2.0 / 3.0, 1.0 / 3.0], EXACT);
    assert!(!r.converged);
}

#[test]
fn two_assets_of_volatility_point_one_and_point_three_at_correlation_half_converge() {
    // R-928: [[0.01, 0.015], [0.015, 0.09]] gives [0.75, 0.25].
    let r = erc_weights(&[vec![0.01, 0.015], vec![0.015, 0.09]]);
    assert_weights(&r.weights, &[0.75, 0.25], TOL);
    assert!(r.converged);
}

#[test]
fn four_equal_volatility_assets_at_correlation_point_three_get_equal_weights() {
    // R-928: volatility 0.2, every correlation 0.3 gives a quarter each.
    let r = erc_weights(&corr_cov(&[0.2; 4], 0.3));
    assert_weights(&r.weights, &[0.25; 4], TOL);
    assert!(r.converged);
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn sessions(n: usize) -> Vec<NaiveDate> {
    let mut d = NaiveDate::from_ymd_opt(2023, 1, 2).expect("date");
    let mut out = Vec::new();
    while out.len() < n {
        if !matches!(d.weekday(), Weekday::Sat | Weekday::Sun) {
            out.push(d);
        }
        d = d.succ_opt().expect("next day");
    }
    out
}

fn context(etfs: &[&Symbol]) -> ToolContext {
    ToolContext {
        calendar: Arc::new(TradingCalendar::new(sessions(400)).expect("calendar")),
        risk_free: sym("BIL"),
        tsmom_lookbacks: vec![12],
        etfs: etfs.iter().map(|s| (*s).clone()).collect(),
        stocks: BTreeSet::new(),
        financial: BTreeSet::new(),
        vol: VolParams {
            com_days: 1e12,
            annualization: 261.0,
            min_obs: 20,
            max_obs: 300,
        },
        params: ToolParams::default(),
    }
}

fn load(view: &mut MemoryView, s: &Symbol, returns: &[f64]) {
    let days = sessions(returns.len() + 1);
    let mut close = 100.0;
    view.push_adj_close(s, days[0], close);
    for (d, r) in days[1..].iter().zip(returns) {
        close *= 1.0 + r;
        view.push_adj_close(s, *d, close);
    }
}

fn pattern(period: &[f64], n: usize) -> Vec<f64> {
    period.iter().copied().cycle().take(n).collect()
}

#[test]
fn signals_at_a_saturday_are_ok_with_both_signals_one() {
    // R-929, D-215, D-222: Erc makes no session check of its own.
    let (a, b) = (sym("AAA"), sym("BBB"));
    let mut view = MemoryView::new();
    load(&mut view, &a, &pattern(&[0.01, -0.01], 300));
    load(&mut view, &b, &pattern(&[0.02, 0.02, -0.02, -0.02], 300));
    let saturday = NaiveDate::from_ymd_opt(2024, 3, 2).expect("date");
    assert_eq!(saturday.weekday(), Weekday::Sat);
    assert_eq!(
        sessions(301).last().copied(),
        NaiveDate::from_ymd_opt(2024, 2, 26)
    );
    let erc = Erc::new(&context(&[&a, &b]));

    let set = erc
        .signals(&[a.clone(), b.clone()], saturday, &view)
        .expect("Ok at a non-session");

    assert_eq!(set.asof, saturday);
    assert_eq!(set.signals.len(), 2);
    assert!(
        (set.signals[&a] - 1.0).abs() < SIGNAL_TOL,
        "{:?}",
        set.signals
    );
    assert!(
        (set.signals[&b] - 1.0).abs() < SIGNAL_TOL,
        "{:?}",
        set.signals
    );
    assert!(set.ineligible.is_empty());
}
