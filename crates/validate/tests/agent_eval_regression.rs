//! `AgentEval.vs_benchmark` and `vs_static_blend`: the regressions of the raw agent returns
//! (R-850 as amended by revision 23; Arch 6.12 rows "`regress`" and "`vs_benchmark`, `vs_static_blend`";
//! D-357).

mod common;

use chrono::NaiveDate;
use common::agent::{agent_config, put, seeded_store, AGENT, PRIMARY_SEED};
use common::{date, store};
use pt_store::agent::NewProposal;
use pt_store::db::Store;
use pt_validate::agent_eval::{agent_returns, evaluate_agent, regress, Regression};

const ALL_CASH: &str = r#"{"allocation":{},"cash":"1"}"#;
const ALL_BIH: &str = common::agent::ALL_BIH;
const CUTOFF: &str = "2024-01-31";
// The tolerance of R-850 and `Defaults` (numeric precision) for an f64 compared with 0 or
// with the same figure of a second fit of the same series.
const TOL: f64 = 1e-9;

// Asserts that both fits are absent, or both present with `n` equal and the three figures within `TOL`.
fn assert_same_fit(got: Option<&Regression>, want: Option<&Regression>, what: &str) {
    assert_eq!(
        got.is_some(),
        want.is_some(),
        "{what}: {got:?} against {want:?}"
    );
    if let (Some(g), Some(w)) = (got, want) {
        assert_eq!(g.n, w.n, "{what}.n");
        assert!(
            (g.alpha - w.alpha).abs() <= TOL,
            "{what}.alpha: {g:?} against {w:?}"
        );
        assert!(
            (g.beta - w.beta).abs() <= TOL,
            "{what}.beta: {g:?} against {w:?}"
        );
        assert!(
            (g.alpha_t - w.alpha_t).abs() <= TOL,
            "{what}.alpha_t: {g:?} against {w:?}"
        );
    }
}

// A valid primary-seed row with the allocation and the allocatable set given.
fn put_row(st: &Store, session: NaiveDate, allocation: &str, allocatable: &str) {
    let stored = st
        .put_proposal(&NewProposal {
            agent_id: AGENT,
            session,
            seed: PRIMARY_SEED,
            bundle_sha256: &"0".repeat(64),
            status: "valid",
            reason: None,
            allocation_json: Some(allocation),
            allocatable_json: allocatable,
            created_at: common::fetched_at(),
        })
        .unwrap();
    assert!(stored, "a fresh proposal row");
}

// R-850 (1): under the base rows each regression is `regress` of the raw series of `agent_returns`;
// the agent trades the benchmark strategy, so the fit is beta 1, alpha 0 over nine returns.
#[test]
fn base_rows_regressions_are_regress_of_the_raw_series() {
    let st = seeded_store();
    let cfg = agent_config(CUTOFF);
    let r = agent_returns(&st, &cfg, AGENT).unwrap();
    let eval = evaluate_agent(&st, &cfg, AGENT).unwrap();
    assert_same_fit(
        eval.vs_benchmark.as_ref(),
        regress(&r.agent, &r.benchmark).as_ref(),
        "vs_benchmark",
    );
    assert_same_fit(
        eval.vs_static_blend.as_ref(),
        regress(&r.agent, &r.static_blend).as_ref(),
        "vs_static_blend",
    );
    let b = eval.vs_benchmark.expect("a regression on the benchmark");
    assert_eq!(b.n, 9);
    assert!((b.beta - 1.0).abs() <= TOL, "beta {}", b.beta);
    assert!(b.alpha.abs() <= TOL, "alpha {}", b.alpha);
    let s = eval.vs_static_blend.expect("a regression on the blend");
    assert_eq!(s.n, 9);
}

// R-850 (2): an all-cash agent has raw returns of exactly 0: beta, alpha and alpha_t are 0.
#[test]
fn all_cash_regresses_to_zero_on_the_benchmark() {
    let st = store();
    for s in common::sessions()
        .into_iter()
        .filter(|s| *s >= date(2024, 2, 26) && *s <= date(2024, 3, 8))
    {
        put_row(&st, s, ALL_CASH, r#"["bh-volscaled-v1","tsmom-v1"]"#);
    }
    let eval = evaluate_agent(&st, &agent_config(CUTOFF), AGENT).unwrap();
    let b = eval.vs_benchmark.expect("a regression on the benchmark");
    assert_eq!(b.n, 9);
    assert!(b.beta.abs() <= TOL, "beta {}", b.beta);
    assert!(b.alpha.abs() <= TOL, "alpha {}", b.alpha);
    assert!(b.alpha_t.abs() <= TOL, "alpha_t {}", b.alpha_t);
}

// R-850 (3): the allocatable set `[]` gives a static blend without variation: `None`.
#[test]
fn empty_allocatable_set_has_no_static_blend_regression() {
    let st = store();
    for s in common::sessions()
        .into_iter()
        .filter(|s| *s >= date(2024, 2, 26) && *s <= date(2024, 3, 8))
    {
        put_row(&st, s, ALL_BIH, "[]");
    }
    let eval = evaluate_agent(&st, &agent_config(CUTOFF), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 9);
    assert_eq!(eval.vs_static_blend, None);
    assert_eq!(eval.vs_benchmark.expect("benchmark fit").n, 9);
}

// R-850 (4): two scored sessions are fewer than 3: both regressions are `None`.
#[test]
fn two_scored_sessions_have_no_regressions() {
    let st = store();
    for d in [date(2024, 2, 26), date(2024, 2, 27), date(2024, 2, 28)] {
        put(&st, AGENT, d, PRIMARY_SEED, "valid");
    }
    let eval = evaluate_agent(&st, &agent_config(CUTOFF), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 2);
    assert_eq!(eval.vs_benchmark, None);
    assert_eq!(eval.vs_static_blend, None);
}

// R-850 (5): the cutoff 2024-03-08 scores no session: both regressions are `None`.
#[test]
fn no_scored_session_has_no_regressions() {
    let eval = evaluate_agent(&seeded_store(), &agent_config("2024-03-08"), AGENT).unwrap();
    assert_eq!(eval.scored_sessions, 0);
    assert_eq!(eval.vs_benchmark, None);
    assert_eq!(eval.vs_static_blend, None);
}
