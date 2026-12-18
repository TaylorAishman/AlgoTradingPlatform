//! `deploy/cron.example` holds the five comment lines of Arch 6.10 "`deploy/cron.example`,
//! exact", verbatim, in order, directly above its one schedule line (R-1103, R-863, D-390,
//! D-124). The fifth line names the stages of step (c) and the primary-seed gate and holds no
//! `source` (R-666).

use std::fs;
use std::path::PathBuf;

const SCHEDULE_LINE: &str = "*/15 * * * * cd /home/you/paper-trader && mkdir -p var && /usr/local/bin/trader run --if-due >> var/run.log 2>&1";

const COMMENT_LINES: [&str; 5] = [
    "# The same line drives ingestion and the agent; add no second line for either.",
    "# With `[ingest]` enabled, `trader run` ticks the ingest feeds before the slot check, so it",
    "# ingests on every fire, then derives after the run.",
    "# With `[agent]` enabled, `trader run` records the agent's proposals after a run that ends ok.",
    "# It records them only at stage `dry_run`, `first_order` or `paper`, and not when the primary seed already has a stored proposal for the session.",
];

fn example_lines() -> Vec<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../deploy/cron.example");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    text.lines().map(str::to_string).collect()
}

// R-1103 (1): the five lines are consecutive lines of the file, in order.
#[test]
fn the_five_comment_lines_are_consecutive_and_in_order() {
    let lines = example_lines();
    let first = lines
        .iter()
        .position(|l| l == COMMENT_LINES[0])
        .expect("first comment line is missing");
    let block: Vec<&str> = lines
        .iter()
        .skip(first)
        .take(COMMENT_LINES.len())
        .map(String::as_str)
        .collect();
    assert_eq!(block, COMMENT_LINES.to_vec());
}

// R-1103 (1): each of the five lines occurs once.
#[test]
fn each_comment_line_occurs_exactly_once() {
    let lines = example_lines();
    let counts: Vec<usize> = COMMENT_LINES
        .iter()
        .map(|want| lines.iter().filter(|l| l.as_str() == *want).count())
        .collect();
    assert_eq!(counts, vec![1, 1, 1, 1, 1]);
}

// R-1103 (2), R-863: the line after the fifth is the one schedule line, unchanged.
#[test]
fn the_schedule_line_directly_follows_the_fifth_comment_line() {
    let lines = example_lines();
    let fifth = lines
        .iter()
        .position(|l| l == COMMENT_LINES[4])
        .expect("fifth comment line is missing");
    assert_eq!(
        lines.get(fifth + 1).map(String::as_str),
        Some(SCHEDULE_LINE)
    );
}

// R-1103 (3), R-666: the fifth line holds no `source` in any letter case.
#[test]
fn the_fifth_comment_line_holds_no_source_in_any_case() {
    let fifth = COMMENT_LINES[4];
    assert!(!fifth.to_lowercase().contains("source"));
    let lines = example_lines();
    let found = lines
        .iter()
        .find(|l| l.as_str() == fifth)
        .expect("fifth comment line is missing");
    assert!(
        !found.to_lowercase().contains("source"),
        "fifth line names source: {found}"
    );
}
