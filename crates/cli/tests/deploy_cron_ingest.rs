//! `deploy/cron.example` keeps its one schedule line and says in comment lines that the same
//! line drives ingestion: the comments name the `[ingest]` and `[agent]` sections (R-863, D-124).

use std::fs;
use std::path::PathBuf;

const SCHEDULE_LINE: &str = "*/15 * * * * cd /home/you/paper-trader && mkdir -p var && /usr/local/bin/trader run --if-due >> var/run.log 2>&1";

fn example_lines() -> Vec<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../deploy/cron.example");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    text.lines().map(str::to_string).collect()
}

fn comment_lines_naming(section: &str) -> Vec<String> {
    example_lines()
        .into_iter()
        .filter(|l| l.starts_with('#') && l.contains(section))
        .collect()
}

// R-863: the one schedule line is unchanged.
#[test]
fn schedule_line_is_the_only_one_and_is_unchanged() {
    let schedule: Vec<String> = example_lines()
        .into_iter()
        .filter(|l| l.starts_with("*/15 * * * *"))
        .collect();
    assert_eq!(schedule, vec![SCHEDULE_LINE.to_string()]);
}

// R-863: a comment line names `[ingest]`.
#[test]
fn a_comment_line_names_the_ingest_section() {
    assert!(
        !comment_lines_naming("[ingest]").is_empty(),
        "no comment line names [ingest]"
    );
}

// R-863: a comment line names `[agent]`.
#[test]
fn a_comment_line_names_the_agent_section() {
    assert!(
        !comment_lines_naming("[agent]").is_empty(),
        "no comment line names [agent]"
    );
}

// R-863: the section names are in comments only; the schedule line and variable lines stay free of them.
#[test]
fn section_names_appear_in_comment_lines_only() {
    for line in example_lines().iter().filter(|l| !l.starts_with('#')) {
        assert!(
            !line.contains("[ingest]") && !line.contains("[agent]"),
            "non-comment line names a section: {line}"
        );
    }
}

// R-863: the added comments do not add a second schedule line.
#[test]
fn no_second_schedule_line_is_added() {
    let schedule_like = example_lines()
        .into_iter()
        .filter(|l| !l.starts_with('#') && l.contains("trader "))
        .count();
    assert_eq!(schedule_like, 1);
}
