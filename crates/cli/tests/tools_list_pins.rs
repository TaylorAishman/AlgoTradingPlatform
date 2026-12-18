//! R-1102 (D-389, D-140): `trader tools list` prints the 16 lines of
//! Arch 6.10 "`trader tools list`, exact" with an empty standard error,
//! whatever the config, and writes no file.

use std::process::{Command, Output};

const LINES: [&str; 16] = [
    "tsmom-v1 etf",
    "bh-volscaled-v1 etf",
    "tsmom-combo-v1 etf",
    "sma10-v1 etf",
    "trend-ema-v1 etf",
    "xsmom-v1 etf",
    "erc-v1 etf",
    "pairs-ggr-v1 etf",
    "alpha101-006-v1 stock",
    "alpha101-009-v1 stock",
    "alpha101-012-v1 stock",
    "alpha101-023-v1 stock",
    "alpha101-101-v1 stock",
    "gpa-v1 stock",
    "lazy-prices-v1 stock",
    "sestm-v1 stock",
];

/// Runs `trader` in a fresh empty directory with the config variables
/// removed and `HOME` set to that directory; returns the output and the
/// names left in the directory afterwards.
fn run_in_empty_dir(args: &[&str]) -> (Output, Vec<String>) {
    let dir = tempfile::tempdir().expect("tempdir");
    let out = Command::new(env!("CARGO_BIN_EXE_trader"))
        .args(args)
        .current_dir(dir.path())
        .env_remove("PT_CONFIG")
        .env_remove("PT_OWNER_FILE")
        .env_remove("PT_SECRETS_FILE")
        .env("HOME", dir.path())
        .output()
        .expect("run trader binary");
    let entries = std::fs::read_dir(dir.path())
        .expect("read dir")
        .map(|e| e.expect("entry").file_name().to_string_lossy().into_owned())
        .collect();
    (out, entries)
}

fn expected_stdout() -> String {
    LINES.iter().map(|l| format!("{l}\n")).collect()
}

#[test]
fn tools_list_without_a_config_prints_the_sixteen_lines_and_writes_nothing() {
    // R-1102 (1): exit 0, exact stdout, empty stderr, no entry left.
    let (out, entries) = run_in_empty_dir(&["tools", "list"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected_stdout());
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    assert_eq!(entries, Vec::<String>::new());
}

#[test]
fn tools_list_with_a_config_naming_no_file_gives_the_same_three_results() {
    // R-1102 (2): `--config missing.toml`, no such file existing.
    let (out, entries) = run_in_empty_dir(&["--config", "missing.toml", "tools", "list"]);
    assert_eq!(out.status.code(), Some(0));
    assert_eq!(String::from_utf8_lossy(&out.stdout), expected_stdout());
    assert_eq!(String::from_utf8_lossy(&out.stderr), "");
    assert_eq!(entries, Vec::<String>::new());
}

#[test]
fn tools_list_two_runs_give_equal_standard_outputs() {
    // R-1102 (3): two runs of (1) agree, byte for byte.
    let (first, _) = run_in_empty_dir(&["tools", "list"]);
    let (second, _) = run_in_empty_dir(&["tools", "list"]);
    assert_eq!(first.stdout, second.stdout);
    assert_eq!(first.stdout.len(), expected_stdout().len());
}

#[test]
fn tools_list_every_line_ends_with_a_newline_and_the_output_has_sixteen() {
    // R-1102 edge row: each line ends with `\n`; no extra trailing text.
    let (out, _) = run_in_empty_dir(&["tools", "list"]);
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    assert!(text.ends_with('\n'));
    assert_eq!(text.matches('\n').count(), 16);
    assert_eq!(
        text.split_inclusive('\n').next_back(),
        Some("sestm-v1 stock\n")
    );
}
