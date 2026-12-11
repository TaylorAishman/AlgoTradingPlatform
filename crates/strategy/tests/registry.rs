//! R-821: `registry::build` builds every ID of `IDS` and refuses any other.

use chrono::NaiveDate;
use pt_calendar::calendar::TradingCalendar;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::estimate::VolParams;
use pt_strategy::registry::{build, kind, ToolContext, ToolParams, UniverseKind, IDS};
use pt_strategy::strategy::Strategy;
use pt_strategy::tsmom::{Tsmom, TsmomParams};
use std::collections::BTreeSet;
use std::sync::Arc;

/// Tolerance for signals: the same code on the same input gives the same
/// value, so only a rounding difference of 1e-12 is allowed (R-821, ST-28).
const TOL: f64 = 1e-12;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn calendar() -> Arc<TradingCalendar> {
    Arc::new(
        TradingCalendar::new(vec![
            d(2024, 1, 31),
            d(2024, 2, 29),
            d(2024, 3, 28),
            d(2024, 4, 1),
        ])
        .expect("ascending sessions"),
    )
}

fn ctx(lookbacks: Vec<u32>) -> ToolContext {
    ToolContext {
        calendar: calendar(),
        risk_free: sym("R"),
        tsmom_lookbacks: lookbacks,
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

fn view() -> MemoryView {
    let mut v = MemoryView::new();
    for (s, a, b) in [
        ("R", 100.0, 102.0),
        ("A", 100.0, 110.0),
        ("B", 100.0, 101.0),
        ("C", 100.0, 102.0),
    ] {
        v.push_adj_close(&sym(s), d(2024, 1, 31), a);
        v.push_adj_close(&sym(s), d(2024, 2, 29), b);
    }
    v
}

#[test]
fn ids_hold_sixteen_distinct_entries() {
    // R-821
    let set: BTreeSet<&str> = IDS.iter().copied().collect();
    assert_eq!(IDS.len(), 16);
    assert_eq!(set.len(), 16);
}

#[test]
fn build_returns_a_strategy_with_the_requested_id_for_each_id() {
    // R-821, D-140
    let c = ctx(vec![1]);
    for id in IDS {
        let s = build(id, &c).unwrap_or_else(|e| panic!("build {id} failed: {e}"));
        assert_eq!(s.id(), id);
    }
}

#[test]
fn build_refuses_an_unknown_id_with_invalid() {
    // R-821
    let c = ctx(vec![1]);
    let err = build("nope", &c).err().expect("unknown id is refused");
    assert_eq!(
        err,
        StrategyError::Invalid("unknown strategy \"nope\"".to_string())
    );
    assert_eq!(
        err.to_string(),
        "invalid strategy input: unknown strategy \"nope\""
    );
}

#[test]
fn build_refuses_the_empty_id_with_invalid() {
    // R-821, edge row: unknown ID
    let c = ctx(vec![1]);
    let err = build("", &c).err().expect("empty id is refused");
    assert_eq!(
        err,
        StrategyError::Invalid("unknown strategy \"\"".to_string())
    );
}

#[test]
fn kind_of_the_two_named_ids_and_an_unknown_id() {
    // R-821, D-140
    assert_eq!(kind("gpa-v1"), Some(UniverseKind::Stock));
    assert_eq!(kind("erc-v1"), Some(UniverseKind::Etf));
    assert_eq!(kind("nope"), None);
}

#[test]
fn kind_of_every_id_follows_the_table_of_arch_6_5() {
    // R-821, D-140
    let etf = [
        "tsmom-v1",
        "bh-volscaled-v1",
        "tsmom-combo-v1",
        "sma10-v1",
        "trend-ema-v1",
        "xsmom-v1",
        "erc-v1",
        "pairs-ggr-v1",
    ];
    for id in IDS {
        let want = if etf.contains(&id) {
            UniverseKind::Etf
        } else {
            UniverseKind::Stock
        };
        assert_eq!(kind(id), Some(want), "kind of {id}");
    }
}

#[test]
fn build_tsmom_gives_the_signals_of_tsmom_with_the_context_lookbacks() {
    // R-821
    let c = ctx(vec![1]);
    let universe = [sym("A"), sym("B"), sym("C")];
    let built = build("tsmom-v1", &c)
        .unwrap_or_else(|e| panic!("build failed: {e}"))
        .signals(&universe, d(2024, 2, 29), &view())
        .expect("built signals");
    let direct = Tsmom::new(
        TsmomParams {
            lookback_months: vec![1],
            risk_free_symbol: sym("R"),
        },
        calendar(),
    )
    .signals(&universe, d(2024, 2, 29), &view())
    .expect("direct signals");
    assert_eq!(built.asof, direct.asof);
    assert_eq!(built.ineligible, direct.ineligible);
    assert_eq!(built.signals.len(), 3);
    for (s, v) in &direct.signals {
        assert!((built.signals[s] - v).abs() < TOL, "signal of {s}");
    }
    // The fixture is not trivial: the three signals are 1, -1, 0.
    assert!((built.signals[&sym("A")] - 1.0).abs() < TOL);
    assert!((built.signals[&sym("B")] + 1.0).abs() < TOL);
    assert!(built.signals[&sym("C")].abs() < TOL);
}

#[test]
fn build_tsmom_reads_the_lookbacks_of_the_context() {
    // R-821: a different `ctx.tsmom_lookbacks` gives the signals of `Tsmom::new` with it
    let c = ctx(vec![2]);
    let universe = [sym("A"), sym("B"), sym("C")];
    // Closes on the asof 2024-03-28 too: lookback 2 anchors at 2024-01-31.
    // B: lookback 1 gives 102.5/101 - 1 > 103/102 - 1 (signal 1), lookback 2
    // gives 102.5/100 - 1 < 103/100 - 1 (signal -1).
    let mut v = view();
    v.push_adj_close(&sym("R"), d(2024, 3, 28), 103.0);
    v.push_adj_close(&sym("A"), d(2024, 3, 28), 120.0);
    v.push_adj_close(&sym("B"), d(2024, 3, 28), 102.5);
    v.push_adj_close(&sym("C"), d(2024, 3, 28), 104.0);
    let built = build("tsmom-v1", &c)
        .unwrap_or_else(|e| panic!("build failed: {e}"))
        .signals(&universe, d(2024, 3, 28), &v)
        .expect("built signals");
    let direct = Tsmom::new(
        TsmomParams {
            lookback_months: vec![2],
            risk_free_symbol: sym("R"),
        },
        calendar(),
    )
    .signals(&universe, d(2024, 3, 28), &v)
    .expect("direct signals");
    assert_eq!(built.asof, direct.asof);
    assert_eq!(built.ineligible, direct.ineligible);
    assert_eq!(built.signals.len(), direct.signals.len());
    for (s, v) in &direct.signals {
        assert!((built.signals[s] - v).abs() < TOL, "signal of {s}");
    }
    // The lookback matters on this fixture: lookback 1 gives B another signal.
    let one = Tsmom::new(
        TsmomParams {
            lookback_months: vec![1],
            risk_free_symbol: sym("R"),
        },
        calendar(),
    )
    .signals(&universe, d(2024, 3, 28), &v)
    .expect("lookback 1 signals");
    assert!((one.signals[&sym("B")] - 1.0).abs() < TOL);
    assert!((built.signals[&sym("B")] + 1.0).abs() < TOL);
}
