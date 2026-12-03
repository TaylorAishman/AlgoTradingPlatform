//! Properties of the target weights and the order plan (R-613), through
//! `common::prop::runner()`.

mod common;

use std::collections::{BTreeMap, BTreeSet};

use chrono::NaiveDate;
use proptest::prelude::*;
use pt_core::money::{round6, Price};
use pt_core::signal::RiskEstimates;
use pt_core::types::{Positions, Side, Symbol};
use pt_portfolio::orders::plan_orders;
use pt_portfolio::weights::{target_weights, SizingParams};
use rust_decimal::Decimal;

fn sym(i: usize) -> Symbol {
    Symbol::new(&format!("S{i}")).unwrap()
}

/// A signal or volatility: mostly finite, sometimes NaN or infinite.
fn maybe_non_finite(finite: std::ops::RangeInclusive<f64>) -> impl Strategy<Value = f64> {
    prop_oneof![
        8 => finite,
        1 => Just(f64::NAN),
        1 => Just(f64::INFINITY),
        1 => Just(f64::NEG_INFINITY),
    ]
}

/// An `f64` in (0, 1], including values below 10^-12 and the bound 1.
fn unit_interval() -> impl Strategy<Value = f64> {
    prop_oneof![
        8 => 0.000001f64..=1.0,
        1 => 1e-15f64..1e-6,
        1 => Just(1.0),
    ]
}

#[derive(Debug, Clone)]
struct SizingCase {
    signals: Vec<f64>,
    vols: Vec<f64>,
    diag: Vec<f64>,
    off: Vec<f64>,
    shortable: Vec<bool>,
    max_weight: f64,
    max_gross: f64,
    target_vol: f64,
}

fn sizing_cases() -> impl Strategy<Value = SizingCase> {
    (1usize..=6).prop_flat_map(|n| {
        (
            prop::collection::vec(maybe_non_finite(-3.0..=3.0), n),
            prop::collection::vec(maybe_non_finite(0.001..=1.0), n),
            prop::collection::vec(0.000001f64..=1.0, n),
            prop::collection::vec(-1.0f64..=1.0, n * n),
            prop::collection::vec(any::<bool>(), n),
            unit_interval(),
            unit_interval(),
            unit_interval(),
        )
            .prop_map(
                |(signals, vols, diag, off, shortable, max_weight, max_gross, target_vol)| {
                    SizingCase {
                        signals,
                        vols,
                        diag,
                        off,
                        shortable,
                        max_weight,
                        max_gross,
                        target_vol,
                    }
                },
            )
    })
}

fn weights_of(c: &SizingCase) -> BTreeMap<Symbol, Decimal> {
    let n = c.signals.len();
    let mut risk = RiskEstimates {
        asof: NaiveDate::from_ymd_opt(2024, 1, 2).unwrap(),
        vols: BTreeMap::new(),
        cov: BTreeMap::new(),
        ineligible: BTreeMap::new(),
    };
    let mut signals = BTreeMap::new();
    let mut shortable = BTreeSet::new();
    for i in 0..n {
        signals.insert(sym(i), c.signals[i]);
        risk.vols.insert(sym(i), c.vols[i]);
        if c.shortable[i] {
            shortable.insert(sym(i));
        }
        for j in 0..n {
            let v = if i == j {
                c.diag[i]
            } else {
                // Symmetric: the (min, max) entry is used for both orders.
                let (lo, hi) = (i.min(j), i.max(j));
                c.off[lo * n + hi]
            };
            risk.cov.insert((sym(i), sym(j)), v);
        }
    }
    let p = SizingParams {
        target_vol: c.target_vol,
        max_weight: c.max_weight,
        max_gross: c.max_gross,
    };
    target_weights(&signals, &risk, &shortable, &p)
}

/// The decimal an `f64` prints as; a text below 10^-12 that `from_scientific` refuses is 0.
fn dec(x: f64) -> Decimal {
    Decimal::from_scientific(&format!("{x:e}")).unwrap_or(Decimal::ZERO)
}

// R-613 (Q13, D-106): every weight has |w| <= round6(max_weight), compared exactly.
#[test]
fn every_weight_is_within_rounded_max_weight_exactly() {
    common::prop::runner()
        .run(&sizing_cases(), |c| {
            let cap = round6(dec(c.max_weight));
            for (s, w) in weights_of(&c) {
                prop_assert!(w.abs() <= cap, "{s}: |{w}| > {cap}");
            }
            Ok(())
        })
        .unwrap();
}

// R-613: the sum of |w| is at most max_gross plus 0.000001 per symbol.
#[test]
fn gross_is_within_max_gross_plus_a_millionth_per_symbol() {
    common::prop::runner()
        .run(&sizing_cases(), |c| {
            let w = weights_of(&c);
            let gross: Decimal = w.values().map(|x| x.abs()).sum();
            let limit = dec(c.max_gross) + Decimal::new(1, 6) * Decimal::from(c.signals.len());
            prop_assert!(gross <= limit, "gross {gross} > {limit}");
            Ok(())
        })
        .unwrap();
}

// R-613: a symbol outside `shortable` has w >= 0.
#[test]
fn a_symbol_outside_shortable_is_never_short() {
    common::prop::runner()
        .run(&sizing_cases(), |c| {
            for (s, w) in weights_of(&c) {
                let i: usize = s.as_str()[1..].parse().unwrap();
                if !c.shortable[i] {
                    prop_assert!(w >= Decimal::ZERO, "{s}: {w}");
                }
            }
            Ok(())
        })
        .unwrap();
}

// R-613: a symbol with a non-finite signal or volatility has w == 0.
#[test]
fn a_symbol_with_a_non_finite_input_has_zero_weight() {
    common::prop::runner()
        .run(&sizing_cases(), |c| {
            let w = weights_of(&c);
            for i in 0..c.signals.len() {
                if !c.signals[i].is_finite() || !c.vols[i].is_finite() {
                    prop_assert_eq!(w[&sym(i)], Decimal::ZERO);
                }
            }
            Ok(())
        })
        .unwrap();
}

#[derive(Debug, Clone)]
struct PlanCase {
    current: Positions,
    target: Positions,
}

fn plan_cases() -> impl Strategy<Value = PlanCase> {
    const MAX: i64 = 1_000_000_000;
    // Per symbol: a current position (maybe absent) and a target (maybe absent).
    prop::collection::vec(
        (
            prop::option::of(prop_oneof![-MAX..=MAX, -5i64..=5]),
            prop::option::of(prop_oneof![-MAX..=MAX, -5i64..=5]),
        ),
        1..=6,
    )
    .prop_map(|rows| {
        let mut current = Positions::new();
        let mut target = Positions::new();
        for (i, (c, t)) in rows.into_iter().enumerate() {
            if let Some(c) = c {
                current.insert(sym(i), c);
            }
            if let Some(t) = t {
                target.insert(sym(i), t);
            }
        }
        PlanCase { current, target }
    })
}

fn prices_for(c: &PlanCase) -> BTreeMap<Symbol, Price> {
    (0..6)
        .map(|i| (sym(i), Price::new(Decimal::new(100 + i as i64, 0)).unwrap()))
        .chain(
            c.current
                .keys()
                .map(|s| (s.clone(), Price::new(Decimal::from(50)).unwrap())),
        )
        .collect()
}

fn signed(side: Side, qty: u64) -> i64 {
    let q = i64::try_from(qty).unwrap();
    if side == Side::Buy {
        q
    } else {
        -q
    }
}

// R-613: applying the orders in order to the current positions gives the target.
#[test]
fn applying_the_planned_orders_reaches_the_target() {
    common::prop::runner()
        .run(&plan_cases(), |c| {
            let orders = plan_orders(&c.current, &c.target, &prices_for(&c)).unwrap();
            let book = orders.iter().fold(c.current.clone(), |mut book, o| {
                *book.entry(o.symbol.clone()).or_insert(0) += signed(o.side, o.qty);
                book
            });
            let mut symbols: BTreeSet<&Symbol> = c.target.keys().collect();
            symbols.extend(c.current.keys());
            for s in symbols {
                prop_assert_eq!(
                    book.get(s).copied().unwrap_or(0),
                    c.target.get(s).copied().unwrap_or(0),
                    "{}",
                    s
                );
            }
            Ok(())
        })
        .unwrap();
}

// R-613: no partial sum of one symbol's orders passes through zero to the other sign.
#[test]
fn no_symbol_crosses_zero_within_one_order() {
    common::prop::runner()
        .run(&plan_cases(), |c| {
            let orders = plan_orders(&c.current, &c.target, &prices_for(&c)).unwrap();
            let mut book = c.current.clone();
            for o in &orders {
                let before = book.get(&o.symbol).copied().unwrap_or(0);
                let after = before + signed(o.side, o.qty);
                prop_assert!(
                    !(before < 0 && after > 0) && !(before > 0 && after < 0),
                    "{}: {before} -> {after}",
                    o.symbol
                );
                book.insert(o.symbol.clone(), after);
            }
            Ok(())
        })
        .unwrap();
}

// R-613: orders are sorted leg 1 sells, leg 1 buys, leg 2 sells, leg 2 buys.
#[test]
fn orders_are_sorted_leg_one_sells_buys_then_leg_two_sells_buys() {
    common::prop::runner()
        .run(&plan_cases(), |c| {
            let orders = plan_orders(&c.current, &c.target, &prices_for(&c)).unwrap();
            let rank = |leg: u8, side: Side| -> u8 {
                match (leg, side) {
                    (1, Side::Sell) => 0,
                    (1, Side::Buy) => 1,
                    (2, Side::Sell) => 2,
                    (2, Side::Buy) => 3,
                    other => panic!("unexpected leg {other:?}"),
                }
            };
            let ranks: Vec<u8> = orders.iter().map(|o| rank(o.leg, o.side)).collect();
            prop_assert!(ranks.windows(2).all(|w| w[0] <= w[1]), "{ranks:?}");
            Ok(())
        })
        .unwrap();
}
