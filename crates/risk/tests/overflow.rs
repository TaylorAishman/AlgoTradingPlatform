//! R-599: `check_orders` rejects, never wraps or panics, where its arithmetic overflows.

use std::collections::BTreeMap;

use pt_core::money::{Money, Price};
use pt_core::types::{OrderIntent, Positions, Side, Symbol};
use pt_risk::pretrade::{check_orders, GateOutcome, Rejection, RiskLimits};
use rust_decimal::Decimal;

fn sym(s: &str) -> Symbol {
    Symbol::new(s).unwrap()
}

fn price(d: Decimal) -> Price {
    Price::new(d).unwrap()
}

fn limits(max_order_notional: Decimal) -> RiskLimits {
    RiskLimits {
        max_order_notional,
        max_weight: Decimal::new(1, 0),
        max_gross: Decimal::new(1, 0),
        daily_loss_limit: Decimal::new(3, 2),
        max_drawdown: Decimal::new(15, 2),
    }
}

fn order(name: &str, side: Side, qty: u64, p: Decimal) -> OrderIntent {
    OrderIntent::new(sym(name), side, qty, 1, price(p)).unwrap()
}

fn run(
    orders: &[OrderIntent],
    held: &[(&str, i64)],
    prices: &[(&str, Decimal)],
    max_order_notional: Decimal,
) -> GateOutcome {
    let mut positions = Positions::new();
    for (s, q) in held {
        positions.insert(sym(s), *q);
    }
    let prices: BTreeMap<Symbol, Price> = prices.iter().map(|(s, p)| (sym(s), price(*p))).collect();
    check_orders(
        orders,
        &positions,
        Money(Decimal::new(100_000, 0)),
        &prices,
        &limits(max_order_notional),
    )
}

fn e27() -> Decimal {
    Decimal::from_i128_with_scale(10_i128.pow(27), 0)
}

// R-599: a quantity above i64::MAX must not wrap to a negative position.
#[test]
fn quantity_above_i64_max_is_rejected_weight_cap() {
    let o = order(
        "A",
        Side::Buy,
        9_223_372_036_854_775_808,
        Decimal::new(1, 4),
    );
    let out = run(std::slice::from_ref(&o), &[], &[], e27());
    assert!(out.approved.is_empty());
    assert_eq!(out.rejected, vec![(o, Rejection::WeightCap)]);
}

// R-599: held i64::MAX plus a buy of 1 must not wrap.
#[test]
fn buy_on_a_position_of_i64_max_is_rejected_weight_cap() {
    let o = order("A", Side::Buy, 1, Decimal::new(1, 4));
    let out = run(std::slice::from_ref(&o), &[("A", i64::MAX)], &[], e27());
    assert!(out.approved.is_empty());
    assert_eq!(out.rejected, vec![(o, Rejection::WeightCap)]);
}

// R-599: notional that overflows Decimal exceeds every limit.
#[test]
fn notional_overflow_is_rejected_order_notional() {
    let o = order("A", Side::Buy, 2, Decimal::MAX);
    let out = run(std::slice::from_ref(&o), &[], &[], e27());
    assert!(out.approved.is_empty());
    assert_eq!(out.rejected, vec![(o, Rejection::OrderNotional)]);
}

// R-599: a gross sum that overflows Decimal rejects every order that passed the first three checks.
#[test]
fn gross_sum_overflow_rejects_every_passing_order_gross() {
    // Each held position values at 4.9e28 or 5e28 (inside Decimal); their sum does not fit.
    let reducing = order("A", Side::Sell, 1, e27());
    let other = order("C", Side::Buy, 1, Decimal::new(1, 0));
    let out = run(
        &[reducing.clone(), other.clone()],
        &[("A", 50), ("B", 50)],
        &[("A", e27()), ("B", e27()), ("C", Decimal::new(1, 0))],
        e27(),
    );
    assert!(out.approved.is_empty());
    assert_eq!(
        out.rejected,
        vec![(reducing, Rejection::Gross), (other, Rejection::Gross)]
    );
}

// R-599: the gross-overflow case as the requirement states it. Held +3 A at
// Decimal::MAX / 4 and +1 B at Decimal::MAX / 10 * 6 sum past Decimal::MAX, so
// the sell of A (reducing) and the buy of C are both rejected Gross, in input order.
#[test]
fn gross_sum_overflow_at_decimal_max_rejects_both_orders_gross() {
    let pa = Decimal::MAX / Decimal::new(4, 0);
    let pb = Decimal::MAX / Decimal::new(10, 0) * Decimal::new(6, 0);
    let pc = Decimal::new(1, 0);
    let sell_a = order("A", Side::Sell, 1, pa);
    let buy_c = order("C", Side::Buy, 1, pc);
    let out = run(
        &[sell_a.clone(), buy_c.clone()],
        &[("A", 3), ("B", 1)],
        &[("A", pa), ("B", pb), ("C", pc)],
        Decimal::MAX,
    );
    assert!(out.approved.is_empty());
    assert_eq!(
        out.rejected,
        vec![(sell_a, Rejection::Gross), (buy_c, Rejection::Gross)]
    );
}

// R-599: the reducing test is unchanged by the checked arithmetic. An order
// that leaves the size unchanged (quantity 0, not buildable through
// `OrderIntent::new` but representable) does not reduce an over-weight long.
#[test]
fn zero_quantity_order_on_an_overweight_long_is_not_reducing() {
    let o = OrderIntent {
        symbol: sym("A"),
        side: Side::Sell,
        qty: 0,
        leg: 1,
        reference_price: price(Decimal::new(100, 0)),
    };
    let out = run(
        std::slice::from_ref(&o),
        &[("A", 1500)],
        &[("A", Decimal::new(100, 0))],
        e27(),
    );
    assert!(out.approved.is_empty());
    assert_eq!(out.rejected, vec![(o, Rejection::WeightCap)]);
}

// R-599: an order that flips the position to a smaller over-weight size on the
// other side is not reducing.
#[test]
fn flip_to_a_smaller_overweight_short_is_not_reducing() {
    let o = order("A", Side::Sell, 2600, Decimal::new(100, 0));
    let out = run(
        std::slice::from_ref(&o),
        &[("A", 1500)],
        &[("A", Decimal::new(100, 0))],
        e27(),
    );
    assert!(out.approved.is_empty());
    assert_eq!(out.rejected, vec![(o, Rejection::WeightCap)]);
}

// R-599: an order that closes a position to zero is reducing, so it is exempt
// from a gross breach left by another held position.
#[test]
fn closing_order_is_reducing_and_exempt_from_gross() {
    let close = order("A", Side::Sell, 1500, Decimal::new(100, 0));
    let out = run(
        std::slice::from_ref(&close),
        &[("A", 1500), ("B", 2000)],
        &[("A", Decimal::new(100, 0)), ("B", Decimal::new(100, 0))],
        e27(),
    );
    assert_eq!(out.approved, vec![close]);
    assert!(out.rejected.is_empty());
}

// R-599: a gross exactly at the cap is not over it.
#[test]
fn gross_exactly_at_the_cap_is_approved() {
    let o = order("A", Side::Buy, 1000, Decimal::new(100, 0));
    let out = run(
        std::slice::from_ref(&o),
        &[],
        &[("A", Decimal::new(100, 0))],
        e27(),
    );
    assert_eq!(out.approved, vec![o]);
    assert!(out.rejected.is_empty());
}

// R-599: an empty order list gives an empty outcome, even when the held
// positions' gross would overflow Decimal.
#[test]
fn empty_order_list_with_overflowing_held_gross_is_empty() {
    let pa = Decimal::MAX / Decimal::new(4, 0);
    let pb = Decimal::MAX / Decimal::new(10, 0) * Decimal::new(6, 0);
    let out = run(&[], &[("A", 3), ("B", 1)], &[("A", pa), ("B", pb)], e27());
    assert!(out.approved.is_empty());
    assert!(out.rejected.is_empty());
}

// R-599: a resulting position whose value (price x position) overflows Decimal
// is rejected WeightCap, even though the quantity, the notional and the
// position itself fit.
#[test]
fn resulting_position_value_overflow_is_rejected_weight_cap() {
    let o = order("A", Side::Buy, 1, e27());
    let out = run(
        std::slice::from_ref(&o),
        &[("A", 99)],
        &[("A", e27())],
        e27(),
    );
    assert!(out.approved.is_empty());
    assert_eq!(out.rejected, vec![(o, Rejection::WeightCap)]);
}

// R-599: a cap whose `fraction * equity` overflows Decimal is unlimited, not zero.
#[test]
fn cap_product_overflow_is_treated_as_unlimited() {
    let o = order("A", Side::Buy, 1, Decimal::new(1, 0));
    let limits = RiskLimits {
        max_order_notional: Decimal::MAX,
        max_weight: Decimal::MAX,
        max_gross: Decimal::MAX,
        daily_loss_limit: Decimal::new(3, 2),
        max_drawdown: Decimal::new(15, 2),
    };
    let out = check_orders(
        std::slice::from_ref(&o),
        &Positions::new(),
        Money(e27()),
        &BTreeMap::new(),
        &limits,
    );
    assert_eq!(out.approved, vec![o]);
    assert!(out.rejected.is_empty());
}
