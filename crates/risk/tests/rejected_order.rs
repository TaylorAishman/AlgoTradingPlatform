use std::collections::BTreeMap;

use pt_core::money::{Money, Price};
use pt_core::types::{OrderIntent, Positions, Side, Symbol};
use pt_risk::pretrade::{check_orders, GateOutcome, Rejection, RiskLimits};
use rust_decimal::Decimal;

fn sym(s: &str) -> Symbol {
    Symbol::new(s).unwrap()
}

fn price(mantissa: i64, scale: u32) -> Price {
    Price::new(Decimal::new(mantissa, scale)).unwrap()
}

fn order(side: Side, qty: u64, symbol: &str, p: Price) -> OrderIntent {
    OrderIntent::new(sym(symbol), side, qty, 1, p).unwrap()
}

fn mixed(orders: &[OrderIntent]) -> GateOutcome {
    mixed_with(Decimal::new(100, 0), Decimal::new(1000, 0), orders)
}

/// The mixed setup of R-659 with the stated equity and `max_order_notional`.
fn mixed_with(equity: Decimal, max_order_notional: Decimal, orders: &[OrderIntent]) -> GateOutcome {
    let mut positions = Positions::new();
    positions.insert(sym("E"), 1000);
    let mut prices: BTreeMap<Symbol, Price> = BTreeMap::new();
    prices.insert(sym("E"), price(1, 0));
    let limits = RiskLimits {
        max_order_notional,
        max_weight: Decimal::new(2, 1),
        max_gross: Decimal::new(1, 0),
        daily_loss_limit: Decimal::new(3, 2),
        max_drawdown: Decimal::new(15, 2),
    };
    check_orders(orders, &positions, Money(equity), &prices, &limits)
}

fn expected_rejected() -> Vec<(OrderIntent, Rejection)> {
    let p = price(1, 0);
    vec![
        (order(Side::Buy, 10, "A", p), Rejection::Gross),
        (order(Side::Buy, 50, "B", p), Rejection::WeightCap),
        (order(Side::Buy, 2000, "C", p), Rejection::OrderNotional),
        (order(Side::Buy, 10, "D", p), Rejection::Gross),
    ]
}

// R-659
#[test]
fn rejected_orders_are_listed_in_input_order_when_none_is_approved() {
    let p = price(1, 0);
    let out = mixed(&[
        order(Side::Buy, 10, "A", p),
        order(Side::Buy, 50, "B", p),
        order(Side::Buy, 2000, "C", p),
        order(Side::Buy, 10, "D", p),
    ]);
    assert!(out.approved.is_empty());
    assert_eq!(out.rejected, expected_rejected());
}

// R-659
#[test]
fn rejected_orders_keep_input_order_around_an_approved_reducing_order() {
    let p = price(1, 0);
    let out = mixed(&[
        order(Side::Buy, 10, "A", p),
        order(Side::Buy, 50, "B", p),
        order(Side::Sell, 100, "E", p),
        order(Side::Buy, 2000, "C", p),
        order(Side::Buy, 10, "D", p),
    ]);
    assert_eq!(out.approved, vec![order(Side::Sell, 100, "E", p)]);
    assert_eq!(out.rejected, expected_rejected());
}

// R-659, decisions.md Q14
#[test]
fn rejected_orders_of_the_q14_batch_are_listed_in_input_order() {
    let p = price(1, 2);
    let mut positions = Positions::new();
    positions.insert(sym("AAA"), -1);
    let limits = RiskLimits {
        max_order_notional: Decimal::new(1, 2),
        max_weight: Decimal::new(5, 1),
        max_gross: Decimal::new(1, 4),
        daily_loss_limit: Decimal::new(3, 2),
        max_drawdown: Decimal::new(15, 2),
    };
    let orders = [
        order(Side::Sell, 1, "BBB", p),
        order(Side::Sell, 73_208_556_547, "BBB", p),
    ];
    let out = check_orders(
        &orders,
        &positions,
        Money(Decimal::new(2, 2)),
        &BTreeMap::new(),
        &limits,
    );
    assert!(out.approved.is_empty());
    assert_eq!(
        out.rejected,
        vec![
            (order(Side::Sell, 1, "BBB", p), Rejection::Gross),
            (
                order(Side::Sell, 73_208_556_547, "BBB", p),
                Rejection::OrderNotional
            ),
        ]
    );
}

// R-659 edge: empty order list
#[test]
fn empty_order_list_rejects_nothing() {
    let out = mixed(&[]);
    assert!(out.approved.is_empty());
    assert!(out.rejected.is_empty());
}

// R-659 edge: equity 0 in the mixed setup
#[test]
fn zero_equity_rejects_every_order_no_equity_in_input_order() {
    let p = price(1, 0);
    let orders = [order(Side::Buy, 10, "A", p), order(Side::Buy, 50, "B", p)];
    let out = mixed_with(Decimal::ZERO, Decimal::new(1000, 0), &orders);
    assert!(out.approved.is_empty());
    assert_eq!(
        out.rejected,
        vec![
            (order(Side::Buy, 10, "A", p), Rejection::NoEquity),
            (order(Side::Buy, 50, "B", p), Rejection::NoEquity),
        ]
    );
}

// R-659 edge: max_order_notional Decimal::MAX, a quantity outside i64
#[test]
fn quantity_outside_i64_keeps_input_order_with_max_notional() {
    let p = price(1, 0);
    let big: u64 = 9_223_372_036_854_775_808;
    let orders = [
        order(Side::Buy, 10, "A", p),
        order(Side::Buy, big, "B", p),
        order(Side::Buy, 10, "D", p),
    ];
    let out = mixed_with(Decimal::new(100, 0), Decimal::MAX, &orders);
    assert!(out.approved.is_empty());
    assert_eq!(
        out.rejected,
        vec![
            (order(Side::Buy, 10, "A", p), Rejection::Gross),
            (order(Side::Buy, big, "B", p), Rejection::WeightCap),
            (order(Side::Buy, 10, "D", p), Rejection::Gross),
        ]
    );
}

// R-659 edge: two equal orders with different reasons
#[test]
fn equal_orders_with_different_reasons_keep_input_order() {
    let p = price(1, 0);
    let out = mixed(&[order(Side::Buy, 15, "A", p), order(Side::Buy, 15, "A", p)]);
    assert!(out.approved.is_empty());
    assert_eq!(
        out.rejected,
        vec![
            (order(Side::Buy, 15, "A", p), Rejection::Gross),
            (order(Side::Buy, 15, "A", p), Rejection::WeightCap),
        ]
    );
}

// R-659 edge: a second call returns an equal outcome
#[test]
fn second_call_returns_an_equal_outcome() {
    let p = price(1, 0);
    let orders = [
        order(Side::Buy, 10, "A", p),
        order(Side::Buy, 50, "B", p),
        order(Side::Sell, 100, "E", p),
        order(Side::Buy, 2000, "C", p),
        order(Side::Buy, 10, "D", p),
    ];
    assert_eq!(mixed(&orders), mixed(&orders));
}
