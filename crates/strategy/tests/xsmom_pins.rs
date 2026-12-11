//! R-927: `xsmom-v1` gives signal 0 to every eligible ETF when every rank is equal, and
//! the mean rank to ETFs of equal momentum (D-217, D-145).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use pt_strategy::xsmom::XsMom;
use std::collections::BTreeSet;
use std::sync::Arc;

/// Float tolerance for the tools (ST-28, Arch 10).
const TOL: f64 = 1e-9;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn run(closes: &[(&str, f64, f64)]) -> SignalSet {
    let ctx = ToolContext {
        calendar: Arc::new(
            TradingCalendar::new(vec![d(2023, 4, 28), d(2024, 3, 28), d(2024, 4, 30)])
                .expect("ascending sessions"),
        ),
        risk_free: sym("BIL"),
        tsmom_lookbacks: vec![1],
        etfs: BTreeSet::new(),
        stocks: BTreeSet::new(),
        financial: BTreeSet::new(),
        vol: VolParams {
            com_days: 60.0,
            annualization: 261.0,
            min_obs: 2,
            max_obs: 100,
        },
        params: ToolParams::default(),
    };
    let mut v = MemoryView::new();
    let names: Vec<Symbol> = closes
        .iter()
        .map(|&(n, e12, e1)| {
            let s = sym(n);
            v.push_adj_close(&s, d(2023, 4, 28), e12);
            v.push_adj_close(&s, d(2024, 3, 28), e1);
            s
        })
        .collect();
    XsMom::new(&ctx)
        .signals(&names, d(2024, 4, 30), &v)
        .expect("signals at a session")
}

fn assert_signals(set: &SignalSet, expected: &[(&str, f64)]) {
    assert_eq!(set.signals.len(), expected.len());
    for &(n, e) in expected {
        let got = set.signals[&sym(n)];
        assert!((got - e).abs() <= TOL, "{n}: {got} vs {e}");
    }
    assert!(set.ineligible.is_empty());
}

#[test]
fn all_ranks_equal_gives_zero_signals() {
    // R-927, D-217: three ETFs, 100 -> 110
    let set = run(&[
        ("A", 100.0, 110.0),
        ("B", 100.0, 110.0),
        ("C", 100.0, 110.0),
    ]);
    assert_signals(&set, &[("A", 0.0), ("B", 0.0), ("C", 0.0)]);
}

#[test]
fn equal_momentum_shares_the_mean_rank() {
    // R-927, D-145: ranks 1.5, 1.5, 3
    let set = run(&[
        ("A", 100.0, 110.0),
        ("B", 100.0, 110.0),
        ("C", 100.0, 120.0),
    ]);
    assert_signals(&set, &[("A", -0.25), ("B", -0.25), ("C", 0.5)]);
}
