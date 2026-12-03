//! Properties of the pre-trade checks (R-614 clauses (a) to (g)), through `common::prop::runner()`.

mod common;

use std::collections::BTreeMap;

use proptest::prelude::*;
use pt_core::money::{Money, Price};
use pt_core::types::{OrderIntent, Positions, Side, Symbol};
use pt_risk::pretrade::{check_orders, GateOutcome, Rejection, RiskLimits};
use rust_decimal::Decimal;

const SYMBOLS: [&str; 4] = ["AAA", "BBB", "CCC", "DDD"];

#[derive(Debug, Clone)]
struct Case {
    orders: Vec<OrderIntent>,
    positions: Positions,
    equity: Money,
    prices: BTreeMap<Symbol, Price>,
    limits: RiskLimits,
}

fn sym(i: usize) -> Symbol {
    Symbol::new(SYMBOLS[i]).unwrap()
}

/// A price from 0.01 to 10^12 in cents.
fn price_cents() -> impl Strategy<Value = i64> {
    prop_oneof![
        4 => 1i64..=100_000,
        2 => 1i64..=100_000_000_000_000,
        1 => Just(100_000_000_000_000i64),
    ]
}

fn qty() -> impl Strategy<Value = u64> {
    prop_oneof![
        4 => 1u64..=1_000,
        2 => 1u64..=1_000_000_000,
        2 => 1u64..=u64::MAX,
        1 => Just(u64::MAX),
    ]
}

fn position() -> impl Strategy<Value = i64> {
    prop_oneof![
        3 => -1_000i64..=1_000,
        2 => any::<i64>(),
        1 => Just(i64::MAX),
        1 => Just(i64::MIN),
    ]
}

/// A fraction in (0, 1] with four places.
fn fraction() -> impl Strategy<Value = Decimal> {
    (1i64..=10_000).prop_map(|n| Decimal::new(n, 4))
}

fn cases() -> impl Strategy<Value = Case> {
    (
        prop::collection::vec(price_cents(), 4),
        prop::collection::vec(prop::option::of(price_cents()), 4),
        prop::collection::vec(prop::option::of(position()), 4),
        prop::collection::vec((0usize..4, any::<bool>(), qty(), 1u8..=2), 0..=12),
        prop_oneof![
            1 => Just(0i64),
            1 => -100_000_000_000i64..=0,
            6 => 1i64..=100_000_000_000_000,
        ],
        (
            prop_oneof![
                4 => 1i64..=100_000_000_000,
                1 => 1i64..=100_000_000_000_000_000,
            ],
            fraction(),
            fraction(),
        ),
    )
        .prop_map(
            |(refs, maps, poss, raw_orders, equity_cents, (notional_cents, weight, gross))| {
                let orders = raw_orders
                    .into_iter()
                    .map(|(i, buy, qty, leg)| OrderIntent {
                        symbol: sym(i),
                        side: if buy { Side::Buy } else { Side::Sell },
                        qty,
                        leg,
                        reference_price: Price::new(Decimal::new(refs[i], 2)).unwrap(),
                    })
                    .collect();
                let mut positions = Positions::new();
                let mut prices = BTreeMap::new();
                for i in 0..4 {
                    if let Some(p) = poss[i] {
                        positions.insert(sym(i), p);
                    }
                    if let Some(c) = maps[i] {
                        prices.insert(sym(i), Price::new(Decimal::new(c, 2)).unwrap());
                    }
                }
                Case {
                    orders,
                    positions,
                    equity: Money(Decimal::new(equity_cents, 2)),
                    prices,
                    limits: RiskLimits {
                        max_order_notional: Decimal::new(notional_cents, 2),
                        max_weight: weight,
                        max_gross: gross,
                        daily_loss_limit: Decimal::new(3, 2),
                        max_drawdown: Decimal::new(15, 2),
                    },
                }
            },
        )
}

fn run_case(c: &Case) -> GateOutcome {
    check_orders(&c.orders, &c.positions, c.equity, &c.prices, &c.limits)
}

fn price_of(c: &Case, o: &OrderIntent) -> Decimal {
    c.prices
        .get(&o.symbol)
        .copied()
        .unwrap_or(o.reference_price)
        .value()
}

/// `sub` is a subsequence of `full`, compared by value.
fn is_subsequence(sub: &[OrderIntent], full: &[OrderIntent]) -> bool {
    let mut it = full.iter();
    sub.iter().all(|s| it.any(|f| f == s))
}

fn sorted_debug(orders: impl Iterator<Item = OrderIntent>) -> Vec<String> {
    let mut v: Vec<String> = orders.map(|o| format!("{o:?}")).collect();
    v.sort();
    v
}

// R-614 (a): the call returns for every case; a panic fails the case.
#[test]
fn check_orders_returns_for_every_case() {
    common::prop::runner()
        .run(&cases(), |c| {
            let out = run_case(&c);
            prop_assert!(out.approved.len() + out.rejected.len() <= c.orders.len());
            Ok(())
        })
        .unwrap();
}

// R-614 (b): approved followed by the orders of rejected is the input as a multiset.
#[test]
fn approved_plus_rejected_is_the_input_as_a_multiset() {
    common::prop::runner()
        .run(&cases(), |c| {
            let out = run_case(&c);
            let both = out
                .approved
                .iter()
                .cloned()
                .chain(out.rejected.iter().map(|(o, _)| o.clone()));
            prop_assert_eq!(sorted_debug(both), sorted_debug(c.orders.iter().cloned()));
            Ok(())
        })
        .unwrap();
}

// R-614 (c), R-659: approved and the rejected orders are each a subsequence of the input.
#[test]
fn approved_and_rejected_each_keep_input_order() {
    common::prop::runner()
        .run(&cases(), |c| {
            let out = run_case(&c);
            let rejected: Vec<OrderIntent> = out.rejected.iter().map(|(o, _)| o.clone()).collect();
            prop_assert!(
                is_subsequence(&out.approved, &c.orders),
                "approved reordered"
            );
            prop_assert!(is_subsequence(&rejected, &c.orders), "rejected reordered");
            Ok(())
        })
        .unwrap();
}

// R-614 (d): with equity replaced by minus its absolute value, every order is NoEquity.
#[test]
fn with_no_equity_every_order_is_rejected_no_equity() {
    common::prop::runner()
        .run(&cases(), |mut c| {
            c.equity = Money(-c.equity.0.abs());
            let out = run_case(&c);
            prop_assert!(out.approved.is_empty(), "approved {:?}", out.approved);
            prop_assert_eq!(out.rejected.len(), c.orders.len());
            for (o, why) in &out.rejected {
                prop_assert_eq!(why, &Rejection::NoEquity, "{:?}", o);
            }
            Ok(())
        })
        .unwrap();
}

// R-614 (e): every approved order has a representable notional within max_order_notional.
#[test]
fn every_approved_order_is_within_max_order_notional() {
    common::prop::runner()
        .run(&cases(), |c| {
            for o in run_case(&c).approved {
                let n = price_of(&c, &o).checked_mul(Decimal::from(o.qty));
                prop_assert!(
                    n.is_some_and(|n| n <= c.limits.max_order_notional),
                    "{:?}: notional {:?} > {}",
                    o,
                    n,
                    c.limits.max_order_notional
                );
            }
            Ok(())
        })
        .unwrap();
}

/// Walks the approved orders with `i128` arithmetic. Returns, per approved order,
/// whether it was reducing against the position held before it, and the final
/// position of each symbol.
fn walk(c: &Case, approved: &[OrderIntent]) -> (Vec<bool>, BTreeMap<Symbol, i128>) {
    let mut pos: BTreeMap<Symbol, i128> = c
        .positions
        .iter()
        .map(|(s, p)| (s.clone(), i128::from(*p)))
        .collect();
    let mut reducing = Vec::new();
    for o in approved {
        let before = pos.get(&o.symbol).copied().unwrap_or(0);
        let d = i128::from(o.qty);
        let after = if o.side == Side::Buy {
            before + d
        } else {
            before - d
        };
        let same_side = after == 0 || after.signum() == before.signum();
        reducing.push(same_side && after.unsigned_abs() < before.unsigned_abs());
        pos.insert(o.symbol.clone(), after);
    }
    (reducing, pos)
}

// R-614 (f): a symbol with an approved non-reducing order ends within max_weight * equity.
#[test]
fn symbols_with_an_approved_non_reducing_order_end_within_max_weight() {
    common::prop::runner()
        .run(&cases(), |c| {
            let out = run_case(&c);
            let (reducing, pos) = walk(&c, &out.approved);
            let touched: BTreeMap<Symbol, Decimal> = out
                .approved
                .iter()
                .zip(&reducing)
                .filter(|(_, r)| !**r)
                .map(|(o, _)| (o.symbol.clone(), price_of(&c, o)))
                .collect();
            let cap = c
                .limits
                .max_weight
                .checked_mul(c.equity.0)
                .expect("max_weight * equity fits a Decimal");
            for (s, price) in touched {
                let q = pos[&s];
                let value = Decimal::try_from_i128_with_scale(q, 0)
                    .ok()
                    .and_then(|q| price.checked_mul(q))
                    .map(|v| v.abs());
                prop_assert!(
                    value.is_some_and(|v| v <= cap),
                    "{s}: position {q} at {price} is {value:?}, cap {cap}"
                );
            }
            Ok(())
        })
        .unwrap();
}

// R-614 (g), R-660: when an order is rejected Gross, every approved order is reducing.
#[test]
fn when_an_order_is_rejected_gross_every_approved_order_is_reducing() {
    common::prop::runner()
        .run(&cases(), |c| {
            let out = run_case(&c);
            if out.rejected.iter().any(|(_, why)| *why == Rejection::Gross) {
                let (reducing, _) = walk(&c, &out.approved);
                for (o, r) in out.approved.iter().zip(&reducing) {
                    prop_assert!(r, "approved {:?} is not reducing", o);
                }
            }
            Ok(())
        })
        .unwrap();
}
