//! Pre-trade order checks.

use std::collections::BTreeMap;

use pt_core::money::{Money, Price};
use pt_core::types::{OrderIntent, Positions, Side, Symbol};
use rust_decimal::Decimal;

/// Configured risk limits.
#[derive(Debug, Clone, PartialEq)]
pub struct RiskLimits {
    pub max_order_notional: Decimal,
    pub max_weight: Decimal,
    pub max_gross: Decimal,
    pub daily_loss_limit: Decimal,
    pub max_drawdown: Decimal,
}

/// Why an order was rejected.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Rejection {
    NoEquity,
    OrderNotional,
    WeightCap,
    Gross,
}

/// Orders split into approved and rejected (with the reason).
#[derive(Debug, Clone, PartialEq)]
pub struct GateOutcome {
    pub approved: Vec<OrderIntent>,
    pub rejected: Vec<(OrderIntent, Rejection)>,
}

/// Check each order against the limits, in order: NoEquity, OrderNotional, WeightCap, Gross.
/// Each order is checked against the position left by the earlier orders that
/// passed the first three checks, an order later rejected `Gross` included. Then the
/// projected gross exposure over the whole batch is checked: if it exceeds
/// `max_gross * equity`, every order that passed the earlier checks is rejected
/// with `Gross`. Orders that only reduce a position (smaller absolute size, same
/// side, no flip through zero) are exempt from the WeightCap and Gross checks;
/// over the gross cap, such an order is approved only when it also reduces the
/// position left by the approved orders before it. An ordered symbol missing from
/// `prices` is valued at the order's reference price; a held symbol with no price
/// at all cannot be valued, so the whole batch is rejected with `Gross` (fail
/// closed), reducing orders included.
///
/// Arithmetic never wraps or panics. A notional too large for `Decimal` is
/// rejected `OrderNotional`. A quantity or resulting position outside `i64`, or
/// a resulting position value too large for `Decimal`, is rejected `WeightCap`.
/// A gross exposure too large for `Decimal` cannot be valued, so every order
/// that passed the earlier checks is rejected `Gross`, reducing orders included.
///
/// `approved` and `rejected` each list their orders in input order.
pub fn check_orders(
    orders: &[OrderIntent],
    positions: &Positions,
    equity: Money,
    prices: &BTreeMap<Symbol, Price>,
    limits: &RiskLimits,
) -> GateOutcome {
    let mut out = GateOutcome {
        approved: Vec::new(),
        rejected: Vec::new(),
    };
    let mut running: BTreeMap<Symbol, i64> =
        positions.iter().map(|(k, v)| (k.clone(), *v)).collect();
    // One outcome per input order, in input order: `Ok(reducing)` when the
    // order passed the per-order checks, else the reason it was rejected.
    let mut outcomes: Vec<Result<bool, Rejection>> = Vec::with_capacity(orders.len());
    // The position after `o` from `before`, and whether `o` is reducing; `None`
    // when the quantity or the resulting position is outside `i64`.
    let step = |before: i64, o: &OrderIntent| -> Option<(i64, bool)> {
        let q = i64::try_from(o.qty).ok()?;
        let after = match o.side {
            Side::Buy => before.checked_add(q)?,
            Side::Sell => before.checked_sub(q)?,
        };
        let same_side = after == 0 || after.signum() == before.signum();
        // An order with a quantity of 0 leaves the size equal, so it is not reducing.
        let smaller = after.unsigned_abs() < before.unsigned_abs();
        Some((after, smaller && same_side))
    };
    let mut any_passed = false;
    for o in orders {
        if equity.0 <= Decimal::ZERO {
            outcomes.push(Err(Rejection::NoEquity));
            continue;
        }
        let price = prices.get(&o.symbol).copied().unwrap_or(o.reference_price);
        // A notional too large for `Decimal` exceeds every limit.
        let notional = price.value().checked_mul(Decimal::from(o.qty));
        let over_notional = match notional {
            Some(n) => n > limits.max_order_notional,
            None => true,
        };
        if over_notional {
            outcomes.push(Err(Rejection::OrderNotional));
            continue;
        }
        // A quantity or resulting position outside `i64` cannot be held.
        let before = running.get(&o.symbol).copied().unwrap_or(0);
        let Some((after, reducing)) = step(before, o) else {
            outcomes.push(Err(Rejection::WeightCap));
            continue;
        };
        if !reducing {
            let value = price.value().checked_mul(Decimal::from(after));
            let over_weight = match value {
                Some(v) => v.abs() > cap(limits.max_weight, equity.0),
                None => true,
            };
            if over_weight {
                outcomes.push(Err(Rejection::WeightCap));
                continue;
            }
        }
        running.insert(o.symbol.clone(), after);
        outcomes.push(Ok(reducing));
        any_passed = true;
    }
    let mut ref_prices: BTreeMap<&Symbol, Price> = BTreeMap::new();
    for o in orders {
        ref_prices.entry(&o.symbol).or_insert(o.reference_price);
    }
    let mut gross = Decimal::ZERO;
    let mut unpriced = false;
    for (sym, qty) in &running {
        if *qty == 0 {
            continue;
        }
        match prices.get(sym).or_else(|| ref_prices.get(sym)) {
            // A gross that overflows `Decimal` cannot be valued: fail closed.
            Some(p) => {
                let sum = p
                    .value()
                    .checked_mul(Decimal::from(*qty))
                    .and_then(|v| gross.checked_add(v.abs()));
                match sum {
                    Some(g) => gross = g,
                    None => unpriced = true,
                }
            }
            None => unpriced = true,
        }
    }
    let over_gross = any_passed && (unpriced || gross > cap(limits.max_gross, equity.0));
    // Over the gross cap, an order is approved only when it also reduces the
    // position left by the approved orders before it.
    let mut left: BTreeMap<Symbol, i64> = positions.iter().map(|(k, v)| (k.clone(), *v)).collect();
    for (o, outcome) in orders.iter().zip(outcomes) {
        match outcome {
            Err(reason) => out.rejected.push((o.clone(), reason)),
            // A reducing order is exempt from the gross cap, but not when the
            // batch cannot be valued at all.
            Ok(reducing) => {
                if !over_gross {
                    out.approved.push(o.clone());
                    continue;
                }
                if unpriced || !reducing {
                    out.rejected.push((o.clone(), Rejection::Gross));
                    continue;
                }
                // The first walk held this quantity in `i64`; a position that
                // would overflow cannot be a reduction.
                let before = left.get(&o.symbol).copied().unwrap_or(0);
                match step(before, o) {
                    Some((after, true)) => {
                        left.insert(o.symbol.clone(), after);
                        out.approved.push(o.clone());
                    }
                    _ => out.rejected.push((o.clone(), Rejection::Gross)),
                }
            }
        }
    }
    out
}

/// `fraction * equity`; a product above `Decimal::MAX` caps at `Decimal::MAX`,
/// which no representable value exceeds.
fn cap(fraction: Decimal, equity: Decimal) -> Decimal {
    fraction.checked_mul(equity).unwrap_or(Decimal::MAX)
}
