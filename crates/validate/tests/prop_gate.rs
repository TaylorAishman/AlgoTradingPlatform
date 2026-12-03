//! Properties of the order gate (R-555 clauses (a) to (e)), through `common::prop::runner()`.

mod common;

use std::cell::Cell;

use chrono::NaiveDate;
use proptest::prelude::*;
use pt_gate::error::GateError;
use pt_gate::gate::{AuthContext, Gate, OrderSummary};
use pt_gate::owner::{FirstOrderApproval, OwnerFile, Stage};

const STRATEGIES: [&str; 3] = ["tsmom", "s2", "s3"];
const SYMBOLS: [&str; 3] = ["SPY", "TLT", "spy"];
const SIDES: [&str; 5] = ["buy", "sell", "hold", "", "BUY"];
const PREFIXES: [&str; 6] = [
    "pt-flatten-",
    "pt-first-",
    "pt-tsmom-v1-",
    "",
    "PT-FLATTEN-",
    "pt-flatten",
];

#[derive(Debug, Clone)]
struct Case {
    owner: OwnerFile,
    order: OrderSummary,
    ctx: AuthContext,
}

fn day(i: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 3, 1 + i).unwrap()
}

fn stage() -> impl Strategy<Value = Stage> {
    prop::sample::select(vec![
        Stage::Backtest,
        Stage::Ingest,
        Stage::DryRun,
        Stage::FirstOrder,
        Stage::Paper,
    ])
}

fn qty() -> impl Strategy<Value = u64> {
    prop_oneof![
        Just(0u64),
        1u64..=10,
        1u64..=1_000_000,
        Just(u64::MAX),
        any::<u64>(),
    ]
}

fn position() -> impl Strategy<Value = i64> {
    prop_oneof![
        Just(0i64),
        -10i64..=10,
        any::<i64>(),
        Just(i64::MIN),
        Just(i64::MAX),
    ]
}

fn order() -> impl Strategy<Value = OrderSummary> {
    (
        0..PREFIXES.len(),
        "[a-z0-9-]{0,6}",
        0..SYMBOLS.len(),
        0..SIDES.len(),
        qty(),
    )
        .prop_map(|(p, suffix, sy, sd, qty)| OrderSummary {
            client_order_id: format!("{}{suffix}", PREFIXES[p]),
            symbol: SYMBOLS[sy].to_string(),
            side: SIDES[sd].to_string(),
            qty,
        })
}

fn ctx() -> impl Strategy<Value = AuthContext> {
    (
        0..STRATEGIES.len(),
        0u32..2,
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
        any::<bool>(),
    )
        .prop_map(|(s, d, halted, risk_reducing, first, sent)| AuthContext {
            strategy_id: STRATEGIES[s].to_string(),
            today: day(d),
            halted,
            risk_reducing,
            is_first_order: first,
            first_order_already_sent: sent,
        })
}

fn owner() -> impl Strategy<Value = OwnerFile> {
    (
        stage(),
        prop::collection::vec(0..STRATEGIES.len(), 0..=3),
        prop::option::of(0u32..2),
        prop::option::of((0..SYMBOLS.len(), 0..SIDES.len(), 1u64..=10, 0u32..2)),
    )
        .prop_map(|(stage, allow, flat, first)| OwnerFile {
            stage,
            strategy_allowlist: allow.iter().map(|&i| STRATEGIES[i].to_string()).collect(),
            account_flat_confirmed_on: flat.map(day),
            first_order: first.map(|(sy, sd, qty, d)| FirstOrderApproval {
                symbol: SYMBOLS[sy].to_string(),
                side: SIDES[sd].to_string(),
                qty,
                max_qty: qty + 5,
                valid_on: day(d),
            }),
            ..OwnerFile::default()
        })
}

fn cases() -> impl Strategy<Value = Case> {
    (owner(), order(), ctx()).prop_map(|(owner, order, ctx)| Case { owner, order, ctx })
}

/// A case in `Paper` or `FirstOrder` that the gate is expected to permit: the owner
/// file is flat-confirmed, the id is not a kill-switch id, nothing is halted.
fn permitted_cases() -> impl Strategy<Value = Case> {
    (cases(), any::<bool>(), "[a-z0-9-]{0,6}").prop_map(|(mut c, first, suffix)| {
        c.owner.account_flat_confirmed_on = Some(day(0));
        c.ctx.halted = false;
        c.ctx.first_order_already_sent = false;
        if first {
            c.owner.stage = Stage::FirstOrder;
            c.order.client_order_id = format!("pt-first-{suffix}");
            c.order.qty = c.order.qty.max(1);
            c.ctx.is_first_order = true;
            c.owner.first_order = Some(FirstOrderApproval {
                symbol: c.order.symbol.clone(),
                side: c.order.side.clone(),
                qty: c.order.qty,
                max_qty: c.order.qty,
                valid_on: c.ctx.today,
            });
        } else {
            c.owner.stage = Stage::Paper;
            c.order.client_order_id = format!("pt-tsmom-v1-{suffix}");
            c.owner.strategy_allowlist.push(c.ctx.strategy_id.clone());
        }
        c
    })
}

/// A kill-switch order against `pos`, either well formed or corrupted in one field.
fn kill_switch_cases() -> impl Strategy<Value = (OrderSummary, i64)> {
    let derived = (position(), "[a-z0-9-]{0,6}", any::<u64>(), 0u8..5).prop_map(
        |(pos, suffix, seed, bend)| {
            let magnitude = pos.unsigned_abs();
            let qty = match bend {
                0 => 1 + seed % magnitude.max(1),
                1 => magnitude,
                2 => magnitude.saturating_add(1),
                3 => 0,
                _ => seed,
            };
            let side = match (pos > 0, bend) {
                (true, 4) | (false, 0..=3) => "buy",
                _ => "sell",
            };
            let order = OrderSummary {
                client_order_id: format!("pt-flatten-{suffix}"),
                symbol: "SPY".to_string(),
                side: side.to_string(),
                qty,
            };
            (order, pos)
        },
    );
    prop_oneof![derived, (order(), position())]
}

/// R-555 (a): in `Backtest`, `Ingest` and `DryRun` no order is authorised.
#[test]
fn authorize_errs_in_stages_below_first_order() {
    let seen = Cell::new(0usize);
    common::prop::runner()
        .run(&cases(), |c| {
            if matches!(
                c.owner.stage,
                Stage::Backtest | Stage::Ingest | Stage::DryRun
            ) {
                seen.set(seen.get() + 1);
                let got = Gate::new(c.owner).authorize(&c.order, &c.ctx);
                prop_assert_eq!(got.err(), Some(GateError::StageForbids));
            }
            Ok(())
        })
        .unwrap();
    assert!(
        seen.get() > 50,
        "only {} cases in the low stages",
        seen.get()
    );
}

/// R-555 (b): no flat confirmation, no permit, in any stage.
#[test]
fn authorize_errs_without_flat_confirmation() {
    let seen = Cell::new(0usize);
    let high = Cell::new(0usize);
    common::prop::runner()
        .run(&cases(), |mut c| {
            c.owner.account_flat_confirmed_on = None;
            let stage = c.owner.stage;
            let got = Gate::new(c.owner).authorize(&c.order, &c.ctx);
            seen.set(seen.get() + 1);
            if matches!(stage, Stage::FirstOrder | Stage::Paper) {
                high.set(high.get() + 1);
                prop_assert_eq!(got.err(), Some(GateError::FlatNotConfirmed));
            } else {
                prop_assert_eq!(got.err(), Some(GateError::StageForbids));
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(seen.get(), 256);
    assert!(
        high.get() > 50,
        "only {} FirstOrder/Paper cases",
        high.get()
    );
}

/// R-555 (c): an id starting `pt-flatten-` is never authorised, whatever else holds.
#[test]
fn authorize_errs_for_every_flatten_id() {
    let kill_only = Cell::new(0usize);
    common::prop::runner()
        .run(&permitted_cases(), |mut c| {
            c.order.client_order_id = format!("pt-flatten-{}", c.order.client_order_id);
            let got = Gate::new(c.owner).authorize(&c.order, &c.ctx);
            if got.as_ref().err() == Some(&GateError::KillSwitchOnly) {
                kill_only.set(kill_only.get() + 1);
            }
            prop_assert_eq!(got.err(), Some(GateError::KillSwitchOnly));
            Ok(())
        })
        .unwrap();
    assert_eq!(kill_only.get(), 256);
}

/// R-555 (c) over every stage and flat state: always `Err`.
#[test]
fn authorize_errs_for_flatten_id_in_every_stage() {
    common::prop::runner()
        .run(&cases(), |mut c| {
            c.order.client_order_id = format!("pt-flatten-{}", c.order.client_order_id);
            let got = Gate::new(c.owner).authorize(&c.order, &c.ctx);
            prop_assert!(got.is_err());
            Ok(())
        })
        .unwrap();
}

/// R-555 (d): a kill-switch permit means a flatten id, `1 <= qty <= |pos|` and the
/// closing side; every other order is `NotRiskReducing`.
#[test]
fn kill_switch_permits_only_closing_flatten_orders() {
    let ok = Cell::new(0usize);
    let err = Cell::new(0usize);
    common::prop::runner()
        .run(&kill_switch_cases(), |(order, pos)| {
            let expected = order.client_order_id.starts_with("pt-flatten-")
                && order.qty >= 1
                && order.qty <= pos.unsigned_abs()
                && ((pos > 0 && order.side == "sell") || (pos < 0 && order.side == "buy"));
            let got = Gate::new(OwnerFile::default()).authorize_kill_switch(&order, pos);
            let granted = got.is_ok();
            match got {
                Ok(permit) => {
                    ok.set(ok.get() + 1);
                    prop_assert!(order.client_order_id.starts_with("pt-flatten-"));
                    prop_assert!(1 <= order.qty && order.qty <= pos.unsigned_abs());
                    prop_assert!(
                        (pos > 0 && order.side == "sell") || (pos < 0 && order.side == "buy")
                    );
                    prop_assert!(permit.matches(&order));
                }
                Err(e) => {
                    err.set(err.get() + 1);
                    prop_assert_eq!(e, GateError::NotRiskReducing);
                }
            }
            prop_assert_eq!(expected, granted);
            Ok(())
        })
        .unwrap();
    assert!(ok.get() > 30, "only {} permits", ok.get());
    assert!(err.get() > 30, "only {} refusals", err.get());
}

/// R-555 (e): a permit matches its own order and no order differing in one field.
#[test]
fn permit_matches_only_its_own_order() {
    let permits = Cell::new(0usize);
    common::prop::runner()
        .run(&permitted_cases(), |c| {
            let permit = Gate::new(c.owner).authorize(&c.order, &c.ctx);
            let permit =
                permit.map_err(|e| TestCaseError::fail(format!("expected a permit, got {e:?}")))?;
            permits.set(permits.get() + 1);
            prop_assert!(permit.matches(&c.order));
            for other in one_field_variants(&c.order) {
                prop_assert!(!permit.matches(&other), "matched {other:?}");
            }
            Ok(())
        })
        .unwrap();
    assert_eq!(permits.get(), 256);
}

/// R-555 (e) for kill-switch permits.
#[test]
fn kill_switch_permit_matches_only_its_own_order() {
    let permits = Cell::new(0usize);
    common::prop::runner()
        .run(&kill_switch_cases(), |(order, pos)| {
            if let Ok(permit) = Gate::new(OwnerFile::default()).authorize_kill_switch(&order, pos) {
                permits.set(permits.get() + 1);
                prop_assert!(permit.matches(&order));
                for other in one_field_variants(&order) {
                    prop_assert!(!permit.matches(&other), "matched {other:?}");
                }
            }
            Ok(())
        })
        .unwrap();
    assert!(permits.get() > 30, "only {} permits", permits.get());
}

/// The order with exactly one of its four fields changed, one variant per field.
fn one_field_variants(o: &OrderSummary) -> Vec<OrderSummary> {
    let id = OrderSummary {
        client_order_id: format!("{}x", o.client_order_id),
        ..o.clone()
    };
    let symbol = OrderSummary {
        symbol: format!("{}x", o.symbol),
        ..o.clone()
    };
    let side = OrderSummary {
        side: format!("{}x", o.side),
        ..o.clone()
    };
    let qty = OrderSummary {
        qty: o.qty.wrapping_add(1),
        ..o.clone()
    };
    vec![id, symbol, side, qty]
}
