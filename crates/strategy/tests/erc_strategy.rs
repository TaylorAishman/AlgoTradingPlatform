//! R-811: the `erc-v1` strategy (Arch 6.5, 6.8 `erc-v1`; S147-D13, D-146, D-210).

use std::collections::BTreeSet;
use std::sync::Arc;

use chrono::{Datelike, NaiveDate, Weekday};
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::erc::{Erc, ID};
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;

/// R-811 states 1e-6 for the signals.
const TOL: f64 = 1e-6;
/// `x_B sigma_B / x_A sigma_A` for the ERC weights of Sigma = [[1, 0, 1], [0, 4, 4], [1, 4, 6]].
const SIGNAL_B: f64 = 0.883_276_794_358;
/// `x_C sigma_C / x_A sigma_A` for the same weights.
const SIGNAL_C: f64 = 0.702_432_286_088;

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
        // A huge centre of mass makes the weights equal, so the weighted
        // covariance of the period-2 and period-4 patterns is exactly zero
        // over 300 returns (75 whole periods of 4).
        vol: VolParams {
            com_days: 1e12,
            annualization: 261.0,
            min_obs: 20,
            max_obs: 300,
        },
        params: ToolParams::default(),
    }
}

/// Closes that start at 100 and compound `returns`, one per session after the first.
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

/// A at 1% (period 2) and B at 2% (period 4), uncorrelated; 300 returns each.
fn two_etf_view(a: &Symbol, b: &Symbol) -> MemoryView {
    let mut view = MemoryView::new();
    load(&mut view, a, &pattern(&[0.01, -0.01], 300));
    load(&mut view, b, &pattern(&[0.02, 0.02, -0.02, -0.02], 300));
    view
}

fn asof_of(returns: usize) -> NaiveDate {
    *sessions(returns + 1).last().expect("non-empty")
}

#[test]
fn uncorrelated_etfs_of_unequal_volatility_both_signal_one() {
    // R-811, S147-D13: x_i sigma_i / max_j (x_j sigma_j) is 1 for both.
    let (a, b) = (sym("AAA"), sym("BBB"));
    let view = two_etf_view(&a, &b);
    let erc = Erc::new(&context(&[&a, &b]));

    let set = erc
        .signals(&[a.clone(), b.clone()], asof_of(300), &view)
        .expect("signals");

    assert_eq!(set.asof, asof_of(300));
    assert!(set.ineligible.is_empty());
    assert_eq!(set.signals.len(), 2);
    assert!((set.signals[&a] - 1.0).abs() < TOL, "{:?}", set.signals);
    assert!((set.signals[&b] - 1.0).abs() < TOL, "{:?}", set.signals);
}

#[test]
fn correlated_etfs_signal_their_risk_parity_exposure_relative_to_the_largest() {
    // R-811, S147-D13: A is 1% (period 2), B is 2% (period 4) and C is
    // A + B + D with D = 1% x (1, -1, -1, 1). The three patterns are
    // orthogonal over 300 returns, so Sigma is proportional to
    // [[1, 0, 1], [0, 4, 4], [1, 4, 6]]. Its ERC weights are about
    // 0.578568, 0.255518, 0.165914, and x_i sigma_i / max_j (x_j sigma_j)
    // is 1, 0.883277 and 0.702432. Inverse-volatility weights would give 1
    // for all three.
    let (a, b, c) = (sym("AAA"), sym("BBB"), sym("CCC"));
    let mut view = two_etf_view(&a, &b);
    load(&mut view, &c, &pattern(&[0.04, 0.0, -0.02, -0.02], 300));
    let erc = Erc::new(&context(&[&a, &b, &c]));

    let set = erc
        .signals(&[a.clone(), b.clone(), c.clone()], asof_of(300), &view)
        .expect("signals");

    assert!(set.ineligible.is_empty());
    assert_eq!(set.signals.len(), 3);
    assert!((set.signals[&a] - 1.0).abs() < TOL, "{:?}", set.signals);
    assert!(
        (set.signals[&b] - SIGNAL_B).abs() < TOL,
        "{:?}",
        set.signals
    );
    assert!(
        (set.signals[&c] - SIGNAL_C).abs() < TOL,
        "{:?}",
        set.signals
    );
}

#[test]
fn symbol_with_insufficient_history_is_ineligible_and_others_still_signal() {
    // R-811: `insufficient_history` from `estimate_risk` is kept as the reason.
    let (a, b, c) = (sym("AAA"), sym("BBB"), sym("CCC"));
    let mut view = two_etf_view(&a, &b);
    let days = sessions(301);
    for (i, d) in days[days.len() - 4..].iter().enumerate() {
        view.push_adj_close(&c, *d, 100.0 + i as f64);
    }
    let erc = Erc::new(&context(&[&a, &b, &c]));

    let set = erc
        .signals(&[a.clone(), b.clone(), c.clone()], asof_of(300), &view)
        .expect("signals");

    assert_eq!(
        set.ineligible.get(&c).map(String::as_str),
        Some("insufficient_history")
    );
    assert!(!set.signals.contains_key(&c));
    assert_eq!(set.ineligible.len(), 1);
    assert!((set.signals[&a] - 1.0).abs() < TOL, "{:?}", set.signals);
    assert!((set.signals[&b] - 1.0).abs() < TOL, "{:?}", set.signals);
}

#[test]
fn symbol_with_zero_volatility_keeps_the_zero_vol_reason() {
    // R-811, Arch 6.8 `erc-v1`: ineligible symbols keep the reason of `estimate_risk`.
    let (a, b, z) = (sym("AAA"), sym("BBB"), sym("ZZZ"));
    let mut view = two_etf_view(&a, &b);
    load(&mut view, &z, &[0.0; 300]);
    let erc = Erc::new(&context(&[&a, &b, &z]));

    let set = erc
        .signals(&[a.clone(), b.clone(), z.clone()], asof_of(300), &view)
        .expect("signals");

    assert_eq!(set.ineligible.get(&z).map(String::as_str), Some("zero_vol"));
    assert!(!set.signals.contains_key(&z));
    assert!((set.signals[&a] - 1.0).abs() < TOL, "{:?}", set.signals);
}

#[test]
fn single_eligible_etf_signals_one() {
    // R-811 edge row "1 by 1 matrix": x = 1, so the signal is x sigma / x sigma = 1.
    let a = sym("AAA");
    let mut view = MemoryView::new();
    load(&mut view, &a, &pattern(&[0.01, -0.01], 300));
    let erc = Erc::new(&context(&[&a]));

    let set = erc
        .signals(std::slice::from_ref(&a), asof_of(300), &view)
        .expect("signals");

    assert_eq!(set.signals.len(), 1);
    assert!((set.signals[&a] - 1.0).abs() < TOL, "{:?}", set.signals);
}

#[test]
fn empty_universe_gives_no_signals_and_no_reasons() {
    // R-811 edge row "empty matrix".
    let a = sym("AAA");
    let erc = Erc::new(&context(&[&a]));

    let set = erc
        .signals(&[], asof_of(300), &MemoryView::new())
        .expect("signals");

    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

#[test]
fn id_is_erc_v1_and_params_canonical_is_empty() {
    // R-811, D-210.
    let a = sym("AAA");
    let erc = Erc::new(&context(&[&a]));

    assert_eq!(ID, "erc-v1");
    assert_eq!(erc.id(), "erc-v1");
    assert_eq!(erc.params_canonical(), "");
}
