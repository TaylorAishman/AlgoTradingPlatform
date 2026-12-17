//! R-862: `trader tools list` prints every registry ID with its kind
//! (Arch 6.10; D-140; registry `IDS` and `kind`), with no config file.

mod common;

use common::{stderr, stdout};
use std::process::{Command, Output};

/// Runs `trader` in an empty directory, so no config file can be found.
fn in_empty_dir(args: &[&str]) -> Output {
    let dir = tempfile::tempdir().expect("tempdir");
    Command::new(env!("CARGO_BIN_EXE_trader"))
        .args(args)
        .current_dir(dir.path())
        .env_remove("PT_CONFIG")
        .env_remove("PT_OWNER_FILE")
        .env_remove("PT_SECRETS_FILE")
        .output()
        .expect("run trader binary")
}

#[test]
fn tools_list_prints_the_sixteen_registry_ids_with_their_kinds_in_order() {
    // R-862, D-140: the order of `IDS`, `<id> <kind>` per line, exit 0.
    let out = in_empty_dir(&["tools", "list"]);
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let expected = "\
tsmom-v1 etf
bh-volscaled-v1 etf
tsmom-combo-v1 etf
sma10-v1 etf
trend-ema-v1 etf
xsmom-v1 etf
erc-v1 etf
pairs-ggr-v1 etf
alpha101-006-v1 stock
alpha101-009-v1 stock
alpha101-012-v1 stock
alpha101-023-v1 stock
alpha101-101-v1 stock
gpa-v1 stock
lazy-prices-v1 stock
sestm-v1 stock
";
    assert_eq!(stdout(&out), expected);
}

#[test]
fn tools_list_first_line_is_tsmom_etf_and_gpa_is_a_stock() {
    // R-862: the first line and the `gpa-v1 stock` line.
    let out = in_empty_dir(&["tools", "list"]);
    let text = stdout(&out);
    let lines: Vec<&str> = text.lines().collect();
    assert_eq!(lines.len(), 16);
    assert_eq!(lines[0], "tsmom-v1 etf");
    assert!(lines.contains(&"gpa-v1 stock"), "lines: {lines:?}");
}

#[test]
fn tools_list_refuses_an_unknown_subcommand_with_exit_two() {
    // R-862 negative: only `list` exists under `tools`.
    let out = in_empty_dir(&["tools", "frobnicate"]);
    assert_eq!(out.status.code(), Some(2));
    assert_eq!(stdout(&out), "");
    assert!(
        stderr(&out).to_lowercase().contains("usage"),
        "stderr: {}",
        stderr(&out)
    );
}

#[test]
fn tools_without_a_subcommand_prints_no_registry_line() {
    // R-862 negative: `tools` alone lists nothing and does not exit 0.
    let out = in_empty_dir(&["tools"]);
    assert_ne!(out.status.code(), Some(0));
    assert!(
        !stdout(&out).contains("tsmom-v1"),
        "stdout: {}",
        stdout(&out)
    );
}
