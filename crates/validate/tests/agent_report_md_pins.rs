//! Pins of the markdown agent report (R-1066, D-365, D-166, Arch 6.12).

mod common;

use std::fs;
use std::path::PathBuf;

use common::agent::{agent_config, seeded_store, AGENT};
use common::date;
use pt_config::config::Config;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report};
use rust_decimal::Decimal;

/// `config(m, x)` of "The report fixture".
fn config(min_sessions: u32, max_invalid: Decimal) -> Config {
    let mut cfg = agent_config("2024-01-31");
    cfg.agent.signoff_min_sessions = min_sessions;
    cfg.agent.signoff_max_invalid_fraction = max_invalid;
    cfg
}

/// The markdown written for `cfg`, in a directory of its own that is removed after.
fn markdown(cfg: &Config, name: &str) -> String {
    let st = seeded_store();
    let eval = evaluate_agent(&st, cfg, AGENT).expect("evaluation");
    let dir: PathBuf =
        std::env::temp_dir().join(format!("pt-validate-{}-{name}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).expect("temporary directory");
    write_agent_report(&st, cfg, &eval, &dir).expect("report written");
    let md = fs::read_to_string(dir.join("agent-report.md")).expect("markdown");
    let _ = fs::remove_dir_all(&dir);
    md
}

fn base(name: &str) -> String {
    markdown(&config(9, Decimal::new(5, 2)), name)
}

fn has_line(md: &str, line: &str) -> bool {
    md.lines().any(|l| l == line)
}

fn position(md: &str, line: &str) -> usize {
    md.lines()
        .position(|l| l == line)
        .unwrap_or_else(|| panic!("line {line:?} is missing"))
}

// R-1066 (1): the first line and the verdict line of a passing report.
#[test]
fn a_passing_report_opens_with_the_title_and_verdict_pass() {
    let md = base("mdp-open");
    assert_eq!(md.lines().next(), Some("# Agent report"));
    assert!(has_line(&md, "Verdict: PASS"));
    assert!(!has_line(&md, "Verdict: FAIL"));
}

// R-1066 (1): a failing report has the upper-case verdict FAIL and no PASS verdict.
#[test]
fn a_failing_report_says_verdict_fail_and_never_verdict_pass() {
    let md = markdown(&config(10, Decimal::new(5, 2)), "mdp-fail");
    assert!(has_line(&md, "Verdict: FAIL"));
    assert!(!has_line(&md, "Verdict: PASS"));
}

// R-1066 (2): the three sign-off table rows, in order, with value, limit and result.
#[test]
fn the_signoff_table_rows_hold_name_value_limit_and_result_in_order() {
    let md = markdown(&config(10, Decimal::new(5, 2)), "mdp-rows");
    let sessions = position(&md, "| sessions | 9 | 10 | FAIL |");
    let fidelity = position(&md, "| fidelity | 0 | 0 | PASS |");
    let validity = position(&md, "| validity | 0.0 | 0.05 | PASS |");
    assert!(sessions < fidelity && fidelity < validity);
}

// R-1066 (3): 20 key lines in the order of Arch 6.12, and the agent_id line.
#[test]
fn twenty_key_lines_come_in_the_fixed_order() {
    let md = base("mdp-keys");
    let keys: Vec<&str> = md
        .lines()
        .filter_map(|l| l.strip_prefix("- "))
        .map(|l| l.split(": ").next().expect("a key"))
        .collect();
    let expected = [
        "agent_id",
        "model_name",
        "weights_sha256",
        "training_cutoff",
        "first_session",
        "scored_sessions",
        "proposals",
        "invalid",
        "errors",
        "invalid_fraction",
        "bundle_mismatches",
        "backfilled_records",
        "sharpe",
        "seed_l1_mean",
        "seed_missing",
        "prompt_tokens",
        "completion_tokens",
        "latency_ms_total",
        "latency_ms_max",
        "model_calls",
    ];
    assert_eq!(keys, expected);
    assert!(has_line(&md, "- agent_id: agent-under-test"));
}

// R-1066 (3): a text value has no quotes; other values are their JSON text.
#[test]
fn text_values_lose_their_quotes_and_numbers_keep_their_json_text() {
    let md = base("mdp-text");
    assert!(has_line(&md, "- training_cutoff: 2024-01-31"));
    assert!(has_line(&md, "- first_session: 2024-02-26"));
    assert!(has_line(&md, "- scored_sessions: 9"));
    assert!(has_line(&md, "- invalid_fraction: 0.0"));
    assert!(has_line(&md, "- seed_l1_mean: -"));
}

// R-1066 (4): an absent regression gives `-` in each of its four cells, and an absent
// sharpe is `-`.
#[test]
fn absent_regressions_and_sharpe_are_written_as_a_dash() {
    let mut cfg = config(9, Decimal::new(5, 2));
    cfg.model.training_cutoff = Some(date(2024, 3, 8));
    let md = markdown(&cfg, "mdp-none");
    assert!(has_line(&md, "| vs_benchmark | - | - | - | - |"));
    assert!(has_line(&md, "| vs_static_blend | - | - | - | - |"));
    assert!(has_line(&md, "- sharpe: -"));
    assert!(has_line(&md, "Verdict: FAIL"));
}

// R-1066 (4): a model without a training cutoff writes `-` for it.
#[test]
fn a_missing_training_cutoff_is_written_as_a_dash() {
    let mut cfg = config(9, Decimal::new(5, 2));
    cfg.model.training_cutoff = None;
    let md = markdown(&cfg, "mdp-nocutoff");
    assert!(has_line(&md, "- training_cutoff: -"));
}

// R-1066 (5): the last line that is not empty is the closing line.
#[test]
fn the_last_non_empty_line_is_the_closing_sentence() {
    let md = base("mdp-last");
    let last = md.lines().rev().find(|l| !l.trim().is_empty());
    assert_eq!(
        last,
        Some("No criterion reads a return: the sign-off judges fidelity and leakage controls.")
    );
}

// R-1066: the regression and sign-off sections appear after the key lines, in order.
#[test]
fn the_sections_follow_the_key_lines_in_order() {
    let md = base("mdp-order");
    let last_key = md
        .lines()
        .collect::<Vec<_>>()
        .iter()
        .rposition(|l| l.starts_with("- model_calls: "))
        .expect("the model_calls line");
    let regressions = position(&md, "## Regressions");
    let signoff = position(&md, "## Sign-off");
    assert!(last_key < regressions && regressions < signoff);
}
