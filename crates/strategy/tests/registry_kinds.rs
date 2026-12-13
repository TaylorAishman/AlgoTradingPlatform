//! R-822: a built strategy emits entries only for universe symbols of its kind,
//! and refuses an `asof` that is not a session (revision 6, D-222).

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
/// value, so only a rounding difference of 1e-12 is allowed (R-822, ST-28).
const TOL: f64 = 1e-12;

fn d(y: i32, m: u32, day: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, day).expect("valid date")
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("valid symbol")
}

fn syms(names: &[&str]) -> BTreeSet<Symbol> {
    names.iter().map(|s| sym(s)).collect()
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

fn ctx() -> ToolContext {
    ToolContext {
        calendar: calendar(),
        risk_free: sym("R"),
        tsmom_lookbacks: vec![1],
        etfs: syms(&["A", "B"]),
        stocks: syms(&["S1", "S2"]),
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

/// Closes for the risk-free symbol, both ETFs, both stocks and the stray
/// symbol on the two sessions 2024-01-31 and 2024-02-29.
fn view() -> MemoryView {
    let mut v = MemoryView::new();
    for (s, a, b) in [
        ("R", 100.0, 102.0),
        ("A", 100.0, 110.0),
        ("B", 100.0, 101.0),
        ("S1", 50.0, 55.0),
        ("S2", 50.0, 49.0),
        ("X", 10.0, 11.0),
    ] {
        v.push_adj_close(&sym(s), d(2024, 1, 31), a);
        v.push_adj_close(&sym(s), d(2024, 2, 29), b);
    }
    v
}

fn mixed_universe() -> Vec<Symbol> {
    ["A", "B", "S1", "S2", "X"].iter().map(|s| sym(s)).collect()
}

#[test]
fn every_id_emits_no_key_outside_its_kind_in_signals_or_ineligible() {
    // R-822, D-140, S157-X09
    let c = ctx();
    let universe = mixed_universe();
    for id in IDS {
        let allowed = match kind(id).expect("kind of a registry id") {
            UniverseKind::Etf => c.etfs.clone(),
            UniverseKind::Stock => c.stocks.clone(),
        };
        let set = build(id, &c)
            .unwrap_or_else(|e| panic!("build {id} failed: {e}"))
            .signals(&universe, d(2024, 2, 29), &view())
            .unwrap_or_else(|e| panic!("signals of {id} failed: {e}"));
        for s in set.signals.keys() {
            assert!(
                allowed.contains(s),
                "{id}: signal key {s:?} is outside its kind"
            );
        }
        for s in set.ineligible.keys() {
            assert!(
                allowed.contains(s),
                "{id}: ineligible key {s:?} is outside its kind"
            );
        }
    }
}

#[test]
fn the_symbol_in_neither_set_is_dropped_by_every_id() {
    // R-822: the stray symbol "X" appears in no result
    let c = ctx();
    let universe = mixed_universe();
    for id in IDS {
        let set = build(id, &c)
            .unwrap_or_else(|e| panic!("build {id} failed: {e}"))
            .signals(&universe, d(2024, 2, 29), &view())
            .unwrap_or_else(|e| panic!("signals of {id} failed: {e}"));
        assert!(!set.signals.contains_key(&sym("X")), "{id}: signal of X");
        assert!(
            !set.ineligible.contains_key(&sym("X")),
            "{id}: ineligible X"
        );
    }
}

#[test]
fn an_etf_id_ignores_the_stocks_and_a_stock_id_ignores_the_etfs() {
    // R-822: each side of the universe is dropped by the other kind
    let c = ctx();
    let universe = mixed_universe();
    for id in IDS {
        let other = match kind(id).expect("kind of a registry id") {
            UniverseKind::Etf => c.stocks.clone(),
            UniverseKind::Stock => c.etfs.clone(),
        };
        let set = build(id, &c)
            .unwrap_or_else(|e| panic!("build {id} failed: {e}"))
            .signals(&universe, d(2024, 2, 29), &view())
            .unwrap_or_else(|e| panic!("signals of {id} failed: {e}"));
        for s in &other {
            assert!(!set.signals.contains_key(s), "{id}: signal of {s:?}");
            assert!(!set.ineligible.contains_key(s), "{id}: ineligible {s:?}");
        }
    }
}

#[test]
fn tsmom_entries_of_the_two_etfs_equal_the_landed_tsmom_on_the_etf_universe() {
    // R-822
    let c = ctx();
    let etf_universe = [sym("A"), sym("B")];
    let built = build("tsmom-v1", &c)
        .unwrap_or_else(|e| panic!("build failed: {e}"))
        .signals(&mixed_universe(), d(2024, 2, 29), &view())
        .expect("built signals");
    let direct = Tsmom::new(
        TsmomParams {
            lookback_months: vec![1],
            risk_free_symbol: sym("R"),
        },
        calendar(),
    )
    .signals(&etf_universe, d(2024, 2, 29), &view())
    .expect("direct signals");
    assert_eq!(built.asof, direct.asof);
    assert_eq!(built.ineligible, direct.ineligible);
    assert_eq!(built.signals.len(), 2);
    for (s, v) in &direct.signals {
        assert!((built.signals[s] - v).abs() < TOL, "signal of {s:?}");
    }
    // The fixture is not trivial: A has excess return above the risk-free, B below.
    assert!((built.signals[&sym("A")] - 1.0).abs() < TOL);
    assert!((built.signals[&sym("B")] + 1.0).abs() < TOL);
}

#[test]
fn every_id_refuses_an_asof_that_is_not_a_session_with_not_a_session() {
    // R-822 (revision 6, D-222): 2024-03-30 is not in the calendar
    let c = ctx();
    let universe = mixed_universe();
    for id in IDS {
        let err = build(id, &c)
            .unwrap_or_else(|e| panic!("build {id} failed: {e}"))
            .signals(&universe, d(2024, 3, 30), &view())
            .err()
            .unwrap_or_else(|| panic!("{id}: a non-session asof was accepted"));
        assert_eq!(err, StrategyError::NotASession(d(2024, 3, 30)), "{id}");
    }
}

#[test]
fn every_id_refuses_a_non_session_asof_on_an_empty_universe_and_an_empty_view() {
    // R-822 edge row: empty universe, asof not a session -> NotASession, whatever the view holds
    let c = ctx();
    for id in IDS {
        let err = build(id, &c)
            .unwrap_or_else(|e| panic!("build {id} failed: {e}"))
            .signals(&[], d(2024, 3, 30), &MemoryView::new())
            .err()
            .unwrap_or_else(|| panic!("{id}: a non-session asof was accepted"));
        assert_eq!(err, StrategyError::NotASession(d(2024, 3, 30)), "{id}");
    }
}

#[test]
fn every_id_gives_no_entries_on_an_empty_universe_at_a_session() {
    // R-822 edge row: empty universe
    let c = ctx();
    for id in IDS {
        let set = build(id, &c)
            .unwrap_or_else(|e| panic!("build {id} failed: {e}"))
            .signals(&[], d(2024, 2, 29), &view())
            .unwrap_or_else(|e| panic!("signals of {id} failed: {e}"));
        assert!(set.signals.is_empty(), "{id}: signals on an empty universe");
        assert!(
            set.ineligible.is_empty(),
            "{id}: ineligible on an empty universe"
        );
    }
}

#[test]
fn a_universe_in_neither_set_gives_no_entries_for_any_id() {
    // R-822: only the stray symbol -> nothing survives the kind filter
    let c = ctx();
    for id in IDS {
        let set = build(id, &c)
            .unwrap_or_else(|e| panic!("build {id} failed: {e}"))
            .signals(&[sym("X")], d(2024, 2, 29), &view())
            .unwrap_or_else(|e| panic!("signals of {id} failed: {e}"));
        assert!(set.signals.is_empty(), "{id}: signals of a stray symbol");
        assert!(
            set.ineligible.is_empty(),
            "{id}: ineligible of a stray symbol"
        );
    }
}
