//! Settlement: bring every open order's state up to date from the broker and
//! record its fills.
//!
//! Fills come from the FILL activities, keyed by activity id (D-19), so
//! reading the same activity again records nothing more.

use std::collections::HashMap;

use chrono::{NaiveTime, TimeZone, Utc};
use pt_alpaca::activities::{fill_activities, WireFill};
use pt_alpaca::orders_read::order_by_client_id;
use pt_core::order_state::OrderState;
use pt_ops::alert::Level;
use pt_ops::error::OpsError;
use pt_store::trading::{Book, FillRow, LedgerEntry, OrderRow};
use rust_decimal::Decimal;

use crate::context::LiveContext;
use crate::error::LiveError;
use crate::halts::set_halt;
use crate::status::map_status;

/// What one call of [`settle`] did.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct SettleReport {
    pub orders_updated: usize,
    pub fills_recorded: usize,
    /// Opening (leg 2) intents whose closing leg 1 is seen `Filled`.
    pub legs_released: usize,
}

/// Asks the broker about every open (`Submitted` or `PartiallyFilled`) order,
/// records each of its fills not yet stored together with a Paper ledger
/// entry, then stores its new state and filled quantity when either has
/// changed. An order the broker does not know is left as it is.
///
/// The stored state never runs ahead of the stored fills: the filled quantity
/// written is at most the sum of the order's stored fills, and the order
/// leaves the open states only when those fills cover what the broker
/// reports filled (the whole order, for `filled`). When the broker's order
/// record is ahead of its activity feed, the order stays `Submitted` or
/// `PartiallyFilled` at the stored quantity, and a later settle picks up the
/// missing fills and the final state.
pub fn settle(ctx: &LiveContext) -> Result<SettleReport, LiveError> {
    let mut report = SettleReport::default();
    let open = [OrderState::Submitted, OrderState::PartiallyFilled];
    let rows = ctx.store.orders_in_states(&open)?;
    let Some(earliest) = rows.iter().map(|r| r.trade_date).min() else {
        abandon_legs(ctx)?;
        return Ok(report);
    };
    let after = Utc.from_utc_datetime(&earliest.and_time(NaiveTime::MIN));
    let activities = fill_activities(ctx.http, after)?;
    let mut stored: HashMap<String, u64> = HashMap::new();
    for f in ctx.store.fills()? {
        *stored.entry(f.broker_order_id).or_default() += f.qty;
    }

    let mut newly_filled: Vec<OrderRow> = Vec::new();
    for row in rows {
        let Some(wire) = order_by_client_id(ctx.http, &row.client_order_id)? else {
            continue;
        };
        let broker_state = match map_status(&wire.status, wire.filled_qty) {
            Ok(state) => state,
            Err(LiveError::UnexpectedStatus(status)) => {
                halt_unexpected(ctx, &row, &status)?;
                continue;
            }
            Err(e) => return Err(e),
        };
        // An off-ledger order keeps its fills and ledger entries out of the
        // books; the broker's own figures stand in for the stored fills.
        let off_ledger = ctx.store.is_off_ledger(&row.client_order_id)?;
        if !off_ledger {
            for fill in activities.iter().filter(|f| f.order_id == wire.id) {
                if record_fill(ctx, &row, fill)? {
                    report.fills_recorded += 1;
                    *stored.entry(fill.order_id.clone()).or_default() += fill.qty;
                }
            }
        }
        let stored_qty = if off_ledger {
            u64::MAX
        } else {
            stored.get(&wire.id).copied().unwrap_or(0)
        };
        let (state, filled_qty) = supported(broker_state, wire.filled_qty, row.qty, stored_qty);
        if state == row.state && filled_qty == row.filled_qty {
            continue;
        }
        if matches!(state, OrderState::Expired | OrderState::Canceled)
            && filled_qty > 0
            && filled_qty < row.qty
        {
            // Recorded before the state change: a crash between the two can
            // repeat the alert on the next settle, never lose it.
            warn(
                ctx,
                "incomplete_fill",
                &format!(
                    "{} order {} ended {state:?} with {} of {} filled",
                    row.symbol, row.client_order_id, filled_qty, row.qty
                ),
            )?;
        }
        ctx.store.set_order_state(
            &row.client_order_id,
            state,
            filled_qty,
            Some(&wire.id),
            ctx.clock.now_utc(),
        )?;
        report.orders_updated += 1;
        if state == OrderState::Filled {
            newly_filled.push(row);
        }
    }
    abandon_legs(ctx)?;
    report.legs_released = released_legs(ctx, &newly_filled)?;
    Ok(report)
}

/// Sets an `unexpected_order_status` halt naming the order and a critical
/// `halt_set` alert, unless one is already active. The order is left as it is.
fn halt_unexpected(ctx: &LiveContext, row: &OrderRow, status: &str) -> Result<(), LiveError> {
    const REASON: &str = "unexpected_order_status";
    let detail = format!(
        "order {} reported status {status}, which the design never causes",
        row.client_order_id
    );
    set_halt(ctx, REASON, &detail)?;
    Ok(())
}

/// Moves each leg-2 intent whose leg 1 (same decision and symbol) ended
/// short (`Expired`, `Canceled` or `Rejected` with less than its quantity
/// filled, a partial fill included) to `Abandoned`, with an `order_abandoned` alert recorded first so a crash
/// between the two repeats the alert rather than losing it.
fn abandon_legs(ctx: &LiveContext) -> Result<(), LiveError> {
    let ended = [
        OrderState::Expired,
        OrderState::Canceled,
        OrderState::Rejected,
    ];
    let dead: Vec<OrderRow> = ctx
        .store
        .orders_in_states(&ended)?
        .into_iter()
        .filter(|o| o.filled_qty < o.qty)
        .collect();
    for o in ctx.store.orders_in_states(&[OrderState::Intent])? {
        if o.leg != 2 || o.decision_id.is_none() {
            continue;
        }
        let Some(leg1) = dead
            .iter()
            .find(|d| d.leg == 1 && d.decision_id == o.decision_id && d.symbol == o.symbol)
        else {
            continue;
        };
        warn(
            ctx,
            "order_abandoned",
            &format!(
                "{} order {} abandoned: leg 1 {} ended {:?} with {} of {} filled",
                o.symbol,
                o.client_order_id,
                leg1.client_order_id,
                leg1.state,
                leg1.filled_qty,
                leg1.qty
            ),
        )?;
        ctx.store.set_order_state(
            &o.client_order_id,
            OrderState::Abandoned,
            0,
            None,
            ctx.clock.now_utc(),
        )?;
    }
    Ok(())
}

/// Logs, posts and stores a settle warning through the alerter. A failed
/// store write is returned, so the state change it announces does not happen.
fn warn(ctx: &LiveContext, code: &str, message: &str) -> Result<(), LiveError> {
    match ctx.alerter.try_alert(
        ctx.store,
        Level::Warn,
        code,
        message,
        None,
        ctx.clock.now_utc(),
    ) {
        Ok(_) => Ok(()),
        Err(OpsError::Store(e)) => Err(LiveError::Store(e)),
        Err(OpsError::Io(e)) => Err(LiveError::Invalid(format!("alert {code}: {e}"))),
    }
}

/// Counts the leg-2 intents whose leg 1 (same decision and symbol) became
/// `Filled` in this settlement, so a repeat settle releases nothing.
fn released_legs(ctx: &LiveContext, filled: &[OrderRow]) -> Result<usize, LiveError> {
    let intents = ctx.store.orders_in_states(&[OrderState::Intent])?;
    Ok(intents
        .iter()
        .filter(|o| o.leg == 2 && leg1_filled(o, filled))
        .count())
}

/// True when `filled` holds the leg 1 of `leg2`'s decision and symbol.
pub(crate) fn leg1_filled(leg2: &OrderRow, filled: &[OrderRow]) -> bool {
    leg2.decision_id.is_some()
        && filled
            .iter()
            .any(|o| o.leg == 1 && o.decision_id == leg2.decision_id && o.symbol == leg2.symbol)
}

/// The state and filled quantity the stored fills support. The broker claims
/// `wire_filled` shares (the whole `order_qty` when its state is `Filled`);
/// while fewer than that are stored, the order stays open at the stored
/// quantity so the next settle retries.
fn supported(
    broker_state: OrderState,
    wire_filled: u64,
    order_qty: u64,
    stored_qty: u64,
) -> (OrderState, u64) {
    let claimed = if broker_state == OrderState::Filled {
        wire_filled.max(order_qty)
    } else {
        wire_filled
    };
    if stored_qty >= claimed {
        (broker_state, claimed)
    } else if stored_qty > 0 {
        (OrderState::PartiallyFilled, stored_qty)
    } else {
        (OrderState::Submitted, 0)
    }
}

/// Stores one fill of `row` and its Paper ledger entry in one transaction,
/// the ledger entry dated by the fill's UTC date. Returns true when the fill
/// is new. Every conversion that can fail happens before the write, so an
/// error stores nothing.
fn record_fill(ctx: &LiveContext, row: &OrderRow, fill: &WireFill) -> Result<bool, LiveError> {
    let qty = i64::try_from(fill.qty)
        .map_err(|_| LiveError::Invalid(format!("fill quantity {} too large", fill.qty)))?
        * row.side.sign();
    let fill_row = FillRow {
        activity_id: fill.id.clone(),
        broker_order_id: fill.order_id.clone(),
        symbol: row.symbol.clone(),
        side: row.side,
        qty: fill.qty,
        price: fill.price,
        at: fill.transaction_time,
    };
    let entry = LedgerEntry {
        book: Book::Paper,
        date: fill.transaction_time.date_naive(),
        kind: "fill".to_string(),
        symbol: Some(row.symbol.clone()),
        qty,
        price: Some(fill.price),
        cash_delta: -(Decimal::from(qty) * fill.price),
        ref_id: Some(fill.id.clone()),
    };
    Ok(ctx.store.record_fill(&fill_row, &entry)?)
}
