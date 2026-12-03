use std::collections::BTreeMap;

use pt_core::money::{Money, Price};
use pt_core::types::{OrderIntent, Positions, Side, Symbol};
use pt_risk::pretrade::{check_orders, GateOutcome, Rejection, RiskLimits};
use rust_decimal::Decimal;

fn sym(s: &str) -> Symbol {
    Symbol::new(s).unwrap()
}

fn one() -> Price {
    Price::new(Decimal::new(1, 0)).unwrap()
}

fn a(side: Side, qty: u64) -> OrderIntent {
    OrderIntent::new(sym("A"), side, qty, 1, one()).unwrap()
}

/// The over-gross setup of R-660 (with B held, unless `with_b` is false).
fn run(a_pos: i64, with_b: bool, max_weight: Decimal, orders: &[OrderIntent]) -> GateOutcome {
    run_with_equity(a_pos, with_b, max_weight, Decimal::new(100, 0), orders)
}

/// `run` with the stated equity.
fn run_with_equity(
    a_pos: i64,
    with_b: bool,
    max_weight: Decimal,
    equity: Decimal,
    orders: &[OrderIntent],
) -> GateOutcome {
    let mut positions = Positions::new();
    positions.insert(sym("A"), a_pos);
    let mut prices: BTreeMap<Symbol, Price> = BTreeMap::new();
    prices.insert(sym("A"), one());
    if with_b {
        positions.insert(sym("B"), 1000);
        prices.insert(sym("B"), one());
    }
    let limits = RiskLimits {
        max_order_notional: Decimal::new(1000, 0),
        max_weight,
        max_gross: Decimal::new(1, 0),
        daily_loss_limit: Decimal::new(3, 2),
        max_drawdown: Decimal::new(15, 2),
    };
    check_orders(orders, &positions, Money(equity), &prices, &limits)
}

fn w(n: i64, scale: u32) -> Decimal {
    Decimal::new(n, scale)
}

fn gross(o: OrderIntent) -> (OrderIntent, Rejection) {
    (o, Rejection::Gross)
}

// R-660, D-113
#[test]
fn sell_after_approved_growth_of_short_is_rejected_in_over_gross_batch() {
    let (b18, s9) = (a(Side::Buy, 18), a(Side::Sell, 9));
    let out = run(-8, true, w(1, 1), &[b18.clone(), s9.clone()]);
    assert_eq!(out.approved, vec![]);
    assert_eq!(out.rejected, vec![gross(b18.clone()), gross(s9.clone())]);
}

// R-660
#[test]
fn reducing_sell_is_approved_and_buy_rejected_in_over_gross_batch() {
    let (b5, s7) = (a(Side::Buy, 5), a(Side::Sell, 7));
    let out = run(10, true, w(2, 1), &[b5.clone(), s7.clone()]);
    assert_eq!(out.approved, vec![s7.clone()]);
    assert_eq!(out.rejected, vec![gross(b5.clone())]);
}

// R-660
#[test]
fn sell_through_zero_is_rejected_in_over_gross_batch() {
    let (b5, s12) = (a(Side::Buy, 5), a(Side::Sell, 12));
    let out = run(10, true, w(2, 1), &[b5.clone(), s12.clone()]);
    assert_eq!(out.approved, vec![]);
    assert_eq!(out.rejected, vec![gross(b5.clone()), gross(s12.clone())]);
}

// R-660
#[test]
fn second_sell_that_flips_the_position_left_by_approved_is_rejected() {
    let (s4, b5, s8) = (a(Side::Sell, 4), a(Side::Buy, 5), a(Side::Sell, 8));
    let out = run(10, true, w(2, 1), &[s4.clone(), b5.clone(), s8.clone()]);
    assert_eq!(out.approved, vec![s4.clone()]);
    assert_eq!(out.rejected, vec![gross(b5.clone()), gross(s8.clone())]);
}

// R-660
#[test]
fn second_sell_that_still_reduces_the_position_left_by_approved_is_approved() {
    let (s4, b5, s6) = (a(Side::Sell, 4), a(Side::Buy, 5), a(Side::Sell, 6));
    let out = run(10, true, w(2, 1), &[s4.clone(), b5.clone(), s6.clone()]);
    assert_eq!(out.approved, vec![s4.clone(), s6.clone()]);
    assert_eq!(out.rejected, vec![gross(b5.clone())]);
}

// R-660
#[test]
fn order_not_reducing_in_first_walk_is_not_approved_later() {
    let (s15, s3) = (a(Side::Sell, 15), a(Side::Sell, 3));
    let out = run(10, true, w(2, 1), &[s15.clone(), s3.clone()]);
    assert_eq!(out.approved, vec![]);
    assert_eq!(out.rejected, vec![gross(s15.clone()), gross(s3.clone())]);
}

// R-660
#[test]
fn within_gross_cap_both_orders_are_approved() {
    let (b18, s9) = (a(Side::Buy, 18), a(Side::Sell, 9));
    let out = run(-8, false, w(1, 1), &[b18.clone(), s9.clone()]);
    assert_eq!(out.approved, vec![b18.clone(), s9.clone()]);
    assert_eq!(out.rejected, vec![]);
}

// R-660 edge: empty order list in the over-gross setup
#[test]
fn empty_order_list_in_over_gross_setup_gives_empty_lists() {
    let out = run(10, true, w(2, 1), &[]);
    assert_eq!(out.approved, vec![]);
    assert_eq!(out.rejected, vec![]);
}

// R-660 edge: equity 0 in the over-gross setup
#[test]
fn zero_equity_in_over_gross_setup_rejects_both_no_equity() {
    let (b18, s9) = (a(Side::Buy, 18), a(Side::Sell, 9));
    let out = run_with_equity(-8, true, w(1, 1), Decimal::ZERO, &[b18.clone(), s9.clone()]);
    assert_eq!(out.approved, vec![]);
    assert_eq!(
        out.rejected,
        vec![(b18, Rejection::NoEquity), (s9, Rejection::NoEquity)]
    );
}

// R-660 edge: the second walk would take the held position to i64::MAX
#[test]
fn buy_that_would_take_the_held_position_to_i64_max_is_rejected() {
    let p = Price::new(Decimal::new(1, 4)).unwrap();
    let mut positions = Positions::new();
    positions.insert(sym("A"), i64::MAX - 1);
    positions.insert(sym("B"), 10_000_000_000_000);
    let mut prices: BTreeMap<Symbol, Price> = BTreeMap::new();
    prices.insert(sym("A"), p);
    prices.insert(sym("B"), one());
    let limits = RiskLimits {
        max_order_notional: Decimal::from_i128_with_scale(10i128.pow(27), 0),
        max_weight: Decimal::new(1, 0),
        max_gross: Decimal::new(1, 4),
        daily_loss_limit: Decimal::new(3, 2),
        max_drawdown: Decimal::new(15, 2),
    };
    let sell = OrderIntent::new(sym("A"), Side::Sell, 9_223_372_036_854_775_807, 1, p).unwrap();
    let buy = OrderIntent::new(sym("A"), Side::Buy, 1, 1, p).unwrap();
    let out = check_orders(
        &[sell.clone(), buy.clone()],
        &positions,
        Money(Decimal::new(10_000_000_000_000_000, 0)),
        &prices,
        &limits,
    );
    assert_eq!(out.approved, vec![]);
    assert_eq!(out.rejected, vec![gross(sell), gross(buy)]);
}

// R-660 edge: two equal reducing sells
#[test]
fn two_equal_reducing_sells_are_both_approved() {
    let s4 = a(Side::Sell, 4);
    let out = run(10, true, w(2, 1), &[s4.clone(), s4.clone()]);
    assert_eq!(out.approved, vec![s4.clone(), s4.clone()]);
    assert_eq!(out.rejected, vec![]);
}

// R-660 edge: a second call returns an equal outcome
#[test]
fn second_call_in_over_gross_setup_returns_an_equal_outcome() {
    let orders = [a(Side::Sell, 4), a(Side::Buy, 5), a(Side::Sell, 6)];
    assert_eq!(
        run(10, true, w(2, 1), &orders),
        run(10, true, w(2, 1), &orders)
    );
}
