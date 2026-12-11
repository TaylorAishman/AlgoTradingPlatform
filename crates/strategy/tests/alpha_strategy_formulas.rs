//! R-817: each `alpha101-*` formula reads exactly the bars it needs and signals the demeaned,
//! unit-gross values of its own formula (S149-D22, S149-C11, D-148).

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::{AdjBar, MemoryView};
use pt_strategy::alphas::Alpha;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{ToolContext, ToolParams};
use pt_strategy::strategy::Strategy;
use std::collections::BTreeSet;
use std::sync::Arc;

/// ST-28: the expected signals and the reference values come from the same arithmetic up to
/// a few roundings of values near 1; 1e-12 is the tightest sensible bound.
const TOL: f64 = 1e-12;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn asof() -> NaiveDate {
    d(2024, 3, 1)
}

fn bar(date: NaiveDate, open: f64, high: f64, low: f64, close: f64) -> AdjBar {
    AdjBar {
        date,
        open,
        high,
        low,
        close,
        volume: 1.0,
    }
}

fn universe(names: &[&str]) -> Vec<Symbol> {
    names.iter().map(|s| sym(s)).collect()
}

/// The 21 consecutive days ending at `asof()`, each a session.
fn long_sessions() -> Vec<NaiveDate> {
    let first = d(2024, 2, 10);
    first.iter_days().take(21).collect()
}

fn long_ctx() -> ToolContext {
    let calendar = Arc::new(TradingCalendar::new(long_sessions()).expect("ascending"));
    ToolContext {
        calendar,
        risk_free: sym("BIL"),
        tsmom_lookbacks: vec![6],
        etfs: BTreeSet::new(),
        stocks: ["A", "B", "C"].iter().map(|s| sym(s)).collect(),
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

/// Pushes the last `n` sessions before and at `asof()` for `s`, with rising prices and
/// volumes that are not proportional to them.
fn push_history(v: &mut MemoryView, s: &str, n: usize) {
    let sessions = long_sessions();
    let start = sessions.len() - n;
    let mut x = 0.0;
    for date in &sessions[start..] {
        x += 1.0;
        let price = 10.0 + x;
        v.push_adj_bar(
            &sym(s),
            AdjBar {
                date: *date,
                open: price,
                high: price,
                low: price,
                close: price,
                volume: 100.0 + x * x,
            },
        );
    }
}

/// `alpha101-<formula>-v1` ranks a stock with exactly `needed` bars and reports one with one
/// fewer as `insufficient_history`.
fn needs_exactly(formula: &str, needed: usize) {
    let id = format!("alpha101-{formula}-v1");
    let a = Alpha::new(&id, &long_ctx()).expect("builds");
    let mut v = MemoryView::new();
    push_history(&mut v, "A", needed);
    push_history(&mut v, "B", needed - 1);
    let set = a
        .signals(&universe(&["A", "B"]), asof(), &v)
        .expect("signals");
    assert_eq!(
        set.ineligible.get(&sym("A")),
        None,
        "{id}: {:?}",
        set.ineligible
    );
    assert!(set.signals.contains_key(&sym("A")), "{id}");
    assert_eq!(
        set.ineligible.get(&sym("B")).map(String::as_str),
        Some("insufficient_history"),
        "{id}"
    );
    assert!(!set.signals.contains_key(&sym("B")), "{id}");
}

#[test]
fn alpha_006_needs_ten_bars() {
    // R-817, S149-F023
    needs_exactly("006", 10);
}

#[test]
fn alpha_009_needs_six_bars() {
    // R-817, S149-F026: five close changes need six closes
    needs_exactly("009", 6);
}

#[test]
fn alpha_012_needs_two_bars() {
    // R-817, S149-F029
    needs_exactly("012", 2);
}

#[test]
fn alpha_023_needs_twenty_bars() {
    // R-817, S149-F040
    needs_exactly("023", 20);
}

#[test]
fn each_formula_signals_its_own_values() -> Result<(), StrategyError> {
    // R-817: three stocks get distinct values of the tool's own formula
    for (formula, needed) in [("006", 10), ("009", 6), ("012", 2), ("023", 20)] {
        let (mut v, mut own) = (MemoryView::new(), std::collections::BTreeMap::new());
        for (s, k) in [("A", 1.0), ("B", 2.0), ("C", 3.0)] {
            for (x, date) in (1u8..).map(f64::from).zip(&long_sessions()[21 - needed..]) {
                let mut b = bar(*date, x * k + x.cos(), x * x * k, 0.0, x * k + x.sin());
                b.volume = 100.0 + 30.0 * (x * k * 0.7).cos();
                v.push_adj_bar(&sym(s), b);
            }
            let bars = pt_core::view::HistoryView::adj_bars(&v, &sym(s), asof(), needed);
            let value = pt_strategy::alphas::alpha_value(formula, &bars);
            own.insert(sym(s), value.expect("value"));
        }
        let a = Alpha::new(&format!("alpha101-{formula}-v1"), &long_ctx())?;
        let set = a.signals(&["A", "B", "C"].map(sym), asof(), &v)?;
        let want = pt_strategy::rank::demean_unit_gross(&own);
        let keys: Vec<&Symbol> = set.signals.keys().collect();
        assert_eq!(keys, want.keys().collect::<Vec<_>>(), "{formula}");
        for (s, w) in &want {
            let got = set.signals[s];
            assert!((got - w).abs() < TOL, "{formula} {s:?}: {got} vs {w}");
        }
    }
    Ok(())
}
