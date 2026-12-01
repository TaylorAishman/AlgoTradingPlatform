//! R-553: `Gate::authorize` refuses a kill-switch order id in every stage
//! (decision D-33; digest S1-R45, S1-R78).

use chrono::NaiveDate;
use pt_gate::error::GateError;
use pt_gate::gate::{AuthContext, Gate, OrderSummary};
use pt_gate::owner::{FirstOrderApproval, OwnerFile, Stage};

fn day(d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 3, d).unwrap()
}

fn gate(stage: Stage, flat: Option<NaiveDate>, approval: Option<FirstOrderApproval>) -> Gate {
    Gate::new(OwnerFile {
        stage,
        strategy_allowlist: vec!["tsmom-v1".to_string()],
        account_flat_confirmed_on: flat,
        first_order: approval,
        ..OwnerFile::default()
    })
}

fn order(id: &str) -> OrderSummary {
    OrderSummary {
        client_order_id: id.to_string(),
        symbol: "SPY".to_string(),
        side: "sell".to_string(),
        qty: 10,
    }
}

fn ctx(halted: bool, risk_reducing: bool, is_first_order: bool) -> AuthContext {
    AuthContext {
        strategy_id: "tsmom-v1".to_string(),
        today: day(1),
        halted,
        risk_reducing,
        is_first_order,
        first_order_already_sent: false,
    }
}

fn approval() -> FirstOrderApproval {
    FirstOrderApproval {
        symbol: "SPY".to_string(),
        side: "sell".to_string(),
        qty: 10,
        max_qty: 10,
        valid_on: day(1),
    }
}

const FLATTEN: &str = "pt-flatten-20240301-SPY";

#[test]
fn paper_refuses_a_flatten_id() {
    // R-553
    let g = gate(Stage::Paper, Some(day(1)), None);
    assert_eq!(
        g.authorize(&order(FLATTEN), &ctx(false, false, false))
            .unwrap_err(),
        GateError::KillSwitchOnly
    );
}

#[test]
fn paper_refuses_a_flatten_id_when_halted_and_risk_reducing() {
    // R-553
    let g = gate(Stage::Paper, Some(day(1)), None);
    assert_eq!(
        g.authorize(&order(FLATTEN), &ctx(true, true, false))
            .unwrap_err(),
        GateError::KillSwitchOnly
    );
}

#[test]
fn first_order_stage_refuses_a_flatten_id_even_with_a_matching_approval() {
    // R-553
    let g = gate(Stage::FirstOrder, Some(day(1)), Some(approval()));
    assert_eq!(
        g.authorize(&order(FLATTEN), &ctx(false, false, true))
            .unwrap_err(),
        GateError::KillSwitchOnly
    );
}

#[test]
fn dry_run_still_reports_stage_forbids_first() {
    // R-553: the stage check stays first
    let g = gate(Stage::DryRun, Some(day(1)), None);
    assert_eq!(
        g.authorize(&order(FLATTEN), &ctx(false, false, false))
            .unwrap_err(),
        GateError::StageForbids
    );
}

#[test]
fn paper_without_flat_confirmation_still_reports_flat_not_confirmed() {
    // R-553
    let g = gate(Stage::Paper, None, None);
    assert_eq!(
        g.authorize(&order(FLATTEN), &ctx(false, false, false))
            .unwrap_err(),
        GateError::FlatNotConfirmed
    );
}

#[test]
fn paper_permits_an_ordinary_strategy_id() {
    // R-553
    let g = gate(Stage::Paper, Some(day(1)), None);
    let o = order("pt-tsmom-v1-20240229-SPY-1");
    let permit = g.authorize(&o, &ctx(false, false, false)).expect("permit");
    assert!(permit.matches(&o));
}

#[test]
fn authorize_kill_switch_still_permits_the_flatten_id() {
    // R-553: unchanged
    let o = order(FLATTEN);
    let permit = gate(Stage::Paper, Some(day(1)), None)
        .authorize_kill_switch(&o, 10)
        .expect("permit");
    assert!(permit.matches(&o));
}

#[test]
fn bare_prefix_is_a_kill_switch_id() {
    // R-553 edge: id `pt-flatten-` alone
    let g = gate(Stage::Paper, Some(day(1)), None);
    assert_eq!(
        g.authorize(&order("pt-flatten-"), &ctx(false, false, false))
            .unwrap_err(),
        GateError::KillSwitchOnly
    );
}

#[test]
fn prefix_match_is_case_sensitive() {
    // R-553 edge: `PT-FLATTEN-x` is not refused by this rule
    let g = gate(Stage::Paper, Some(day(1)), None);
    assert!(g
        .authorize(&order("PT-FLATTEN-x"), &ctx(false, false, false))
        .is_ok());
}

#[test]
fn empty_id_is_not_a_kill_switch_id() {
    // R-553 edge: existing rules apply
    let g = gate(Stage::Paper, Some(day(1)), None);
    assert!(g.authorize(&order(""), &ctx(false, false, false)).is_ok());
}

#[test]
fn kill_switch_only_message_is_fixed() {
    // architecture.md Interfaces: Display text
    assert_eq!(
        GateError::KillSwitchOnly.to_string(),
        "kill-switch orders are sent only by the kill switch"
    );
}
