//! R-554: first-order authorisation requires a `pt-first-` client order id.

use chrono::NaiveDate;
use pt_gate::error::GateError;
use pt_gate::gate::{AuthContext, Gate, OrderSummary};
use pt_gate::owner::{FirstOrderApproval, OwnerFile, Stage};

fn day() -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 3, 1).unwrap()
}

fn gate() -> Gate {
    Gate::new(OwnerFile {
        stage: Stage::FirstOrder,
        account_flat_confirmed_on: Some(day()),
        first_order: Some(FirstOrderApproval {
            symbol: "SPY".to_string(),
            side: "buy".to_string(),
            qty: 1,
            max_qty: 1,
            valid_on: day(),
        }),
        ..OwnerFile::default()
    })
}

fn order(id: &str) -> OrderSummary {
    OrderSummary {
        client_order_id: id.to_string(),
        symbol: "SPY".to_string(),
        side: "buy".to_string(),
        qty: 1,
    }
}

fn ctx() -> AuthContext {
    AuthContext {
        strategy_id: "tsmom-v1".to_string(),
        today: day(),
        halted: false,
        risk_reducing: false,
        is_first_order: true,
        first_order_already_sent: false,
    }
}

#[test]
fn strategy_order_id_is_a_first_order_mismatch() {
    // R-554, D-34
    assert_eq!(
        gate()
            .authorize(&order("pt-tsmom-v1-20240229-SPY-1"), &ctx())
            .err(),
        Some(GateError::FirstOrderMismatch)
    );
}

#[test]
fn first_order_ids_get_a_permit_bound_to_them() {
    // R-554, D-34
    for id in ["pt-first-20240301-SPY", "pt-first-20240301-SPY-r1"] {
        let permit = gate().authorize(&order(id), &ctx()).expect(id);
        assert!(permit.matches(&order(id)), "{id}");
    }
}

#[test]
fn prefix_match_is_case_sensitive() {
    // R-554 edge case: case
    assert_eq!(
        gate()
            .authorize(&order("PT-FIRST-20240301-SPY"), &ctx())
            .err(),
        Some(GateError::FirstOrderMismatch)
    );
}

#[test]
fn empty_id_is_a_first_order_mismatch() {
    // R-554 edge case: empty id
    assert_eq!(
        gate().authorize(&order(""), &ctx()).err(),
        Some(GateError::FirstOrderMismatch)
    );
}

#[test]
fn already_sent_is_reported_before_the_id_check() {
    // R-554 edge case: `first_order_already_sent` unchanged
    let mut c = ctx();
    c.first_order_already_sent = true;
    assert_eq!(
        gate()
            .authorize(&order("pt-tsmom-v1-20240229-SPY-1"), &c)
            .err(),
        Some(GateError::FirstOrderAlreadySent)
    );
}

#[test]
fn wrong_day_stays_a_mismatch_with_a_first_order_id() {
    // R-554 edge case: `today != valid_on` unchanged
    let mut c = ctx();
    c.today = NaiveDate::from_ymd_opt(2024, 3, 4).unwrap();
    assert_eq!(
        gate().authorize(&order("pt-first-20240301-SPY"), &c).err(),
        Some(GateError::FirstOrderMismatch)
    );
}

#[test]
fn paper_stage_does_not_apply_the_prefix_rule() {
    // R-554 edge case: stage `Paper`, rule not applied
    let g = Gate::new(OwnerFile {
        stage: Stage::Paper,
        strategy_allowlist: vec!["tsmom-v1".to_string()],
        account_flat_confirmed_on: Some(day()),
        ..OwnerFile::default()
    });
    let o = order("pt-tsmom-v1-20240229-SPY-1");
    let mut c = ctx();
    c.is_first_order = false;
    assert!(g.authorize(&o, &c).expect("permit").matches(&o));
}
