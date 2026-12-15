//! The held allocation of the agent series and the cash scaling (R-1052, R-1058).

mod common;

use chrono::{Datelike, NaiveDate, Weekday};
use common::agent::{agent_config, put, put_range, seeded_store, AGENT};
use common::{date, store};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::agent_returns;

const ALL_CASH: &str = r#"{"allocation":{},"cash":"1"}"#;
const HALF_CASH: &str = r#"{"allocation":{"bh-volscaled-v1":"0.5"},"cash":"0.5"}"#;
// Two series of one simulation path differ by rounding only (standards row 93; ST-28).
const TOL: f64 = 1e-12;

fn weekdays(from: NaiveDate, to: NaiveDate) -> Vec<NaiveDate> {
    from.iter_days()
        .take_while(|d| *d <= to)
        .filter(|d| !matches!(d.weekday(), Weekday::Sat | Weekday::Sun))
        .collect()
}

// One valid primary-seed row of `allocation` on every weekday from `from` to `to`.
fn put_allocation(store: &Store, from: NaiveDate, to: NaiveDate, allocation: &str) {
    for session in weekdays(from, to) {
        let stored = store
            .put_proposal(&NewProposal {
                agent_id: AGENT,
                session,
                seed: 1,
                bundle_sha256: &"0".repeat(64),
                status: "valid",
                reason: None,
                allocation_json: Some(allocation),
                allocatable_json: r#"["bh-volscaled-v1","tsmom-v1"]"#,
                created_at: common::fetched_at(),
            })
            .expect("proposal stored");
        assert!(stored, "a fresh proposal row");
    }
}

fn put_status(store: &Store, from: NaiveDate, to: NaiveDate, status: &str) {
    weekdays(from, to)
        .into_iter()
        .for_each(|d| put(store, AGENT, d, 1, status));
}

fn series(store: &Store) -> Vec<f64> {
    agent_returns(store, &agent_config("2024-01-31"), AGENT)
        .unwrap()
        .agent
}

fn base_series() -> Vec<f64> {
    series(&seeded_store())
}

// Asserts equal lengths and each pair of returns within `TOL`.
fn assert_series_close(got: &[f64], want: &[f64]) {
    assert_eq!(got.len(), want.len());
    for (g, w) in got.iter().zip(want) {
        assert!((g - w).abs() <= TOL, "{got:?} against {want:?}");
    }
}

fn abs_sum(values: &[f64]) -> f64 {
    values.iter().map(|r| r.abs()).sum()
}

// R-1052 (1): all cash then ALL_BIH; the first move is the return of 03-05.
#[test]
fn a_change_at_a_session_first_moves_the_next_session_return() {
    let st = store();
    put_allocation(&st, date(2024, 2, 26), date(2024, 3, 1), ALL_CASH);
    put_range(&st, AGENT, date(2024, 3, 4), date(2024, 3, 8));
    let got = agent_returns(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(got.dates[4], date(2024, 3, 5));
    assert_eq!(got.agent.len(), 9);
    assert!(got.agent[..4].iter().all(|r| *r == 0.0), "{:?}", got.agent);
    assert!(got.agent[4].abs() > TOL, "{:?}", got.agent);
}

// R-1052 (2): valid rows on 02-26 and 03-08 only hold the first allocation throughout.
#[test]
fn valid_rows_on_first_and_last_sessions_only_equal_the_base_series() {
    let st = store();
    put(&st, AGENT, date(2024, 2, 26), 1, "valid");
    put(&st, AGENT, date(2024, 3, 8), 1, "valid");
    let held = series(&st);
    assert_eq!(held.len(), 9);
    assert_series_close(&held, &base_series());
}

// R-1052 (3): invalid and error rows hold the latest earlier valid allocation.
#[test]
fn invalid_and_error_rows_hold_the_latest_earlier_valid_allocation() {
    let st = store();
    put(&st, AGENT, date(2024, 2, 26), 1, "valid");
    put_status(&st, date(2024, 2, 27), date(2024, 3, 1), "invalid");
    put_status(&st, date(2024, 3, 4), date(2024, 3, 7), "error");
    put(&st, AGENT, date(2024, 3, 8), 1, "valid");
    let held = series(&st);
    assert_eq!(held.len(), 9);
    assert_series_close(&held, &base_series());
}

// R-1052 (4): no valid row yet means no position; the first valid row is 03-01.
#[test]
fn sessions_before_the_first_valid_row_hold_no_position() {
    let st = store();
    put_status(&st, date(2024, 2, 26), date(2024, 2, 29), "invalid");
    put_range(&st, AGENT, date(2024, 3, 1), date(2024, 3, 8));
    let got = agent_returns(&st, &agent_config("2024-01-31"), AGENT).unwrap();
    assert_eq!(got.dates[3], date(2024, 3, 4));
    assert_eq!(got.agent.len(), 9);
    assert!(got.agent[..3].iter().all(|r| *r == 0.0), "{:?}", got.agent);
    assert!(got.agent[3].abs() > TOL, "{:?}", got.agent);
}

// R-1052 (5): error rows on every session never hold a position.
#[test]
fn error_rows_on_every_session_return_nine_exact_zeros() {
    let st = store();
    put_status(&st, date(2024, 2, 26), date(2024, 3, 8), "error");
    assert_eq!(series(&st), vec![0.0; 9]);
}

// R-1058: half cash scales the absolute returns to about half of the no-cash sum.
#[test]
fn half_cash_scales_the_returns_to_about_half() {
    let full = abs_sum(&base_series());
    let st = store();
    put_allocation(&st, date(2024, 2, 26), date(2024, 3, 8), HALF_CASH);
    let half = abs_sum(&series(&st));
    assert!(full > 0.0, "full {full}");
    assert!(half > 0.4 * full, "half {half} full {full}");
    assert!(half < 0.6 * full, "half {half} full {full}");
}
