//! R-768: `trader --help` lists `ingest`, `agent` and `tools` after the landed commands.

mod common;

use common::{stdout, trader};

const LANDED: [&str; 16] = [
    "config",
    "gates",
    "calendar",
    "data",
    "universe",
    "doctor",
    "capture",
    "backtest",
    "validate",
    "run",
    "halt",
    "cancel-open",
    "flatten",
    "report",
    "status",
    "signoff",
];

/// The command names of the `Commands:` block, in order.
fn command_names(text: &str) -> Vec<String> {
    text.lines()
        .skip_while(|l| l.trim_end() != "Commands:")
        .skip(1)
        .take_while(|l| l.starts_with("  "))
        .filter_map(|l| l.split_whitespace().next())
        .map(str::to_string)
        .collect()
}

fn names_of(args: &[&str]) -> Vec<String> {
    let out = trader(args);
    assert_eq!(out.status.code(), Some(0), "{args:?}");
    command_names(&stdout(&out))
}

fn position(names: &[String], name: &str) -> usize {
    names
        .iter()
        .position(|n| n == name)
        .unwrap_or_else(|| panic!("`{name}` missing from {names:?}"))
}

#[test]
fn top_level_help_lists_ingest_agent_and_tools_as_commands() {
    // R-768, D-124
    let names = names_of(&["--help"]);
    for new in ["ingest", "agent", "tools"] {
        assert!(names.iter().any(|n| n == new), "`{new}` missing: {names:?}");
    }
}

#[test]
fn top_level_help_still_lists_every_landed_command() {
    // R-768
    let names = names_of(&["--help"]);
    let missing: Vec<&str> = LANDED
        .into_iter()
        .filter(|c| !names.iter().any(|n| n == c))
        .collect();
    assert!(missing.is_empty(), "landed commands missing: {missing:?}");
}

#[test]
fn new_commands_come_after_every_landed_command_in_order() {
    // R-768: "after the landed commands"
    let names = names_of(&["--help"]);
    let last_landed = LANDED.iter().map(|c| position(&names, c)).max();
    let (ingest, agent, tools) = (
        position(&names, "ingest"),
        position(&names, "agent"),
        position(&names, "tools"),
    );
    assert!(last_landed < Some(ingest), "{names:?}");
    assert!(ingest < agent && agent < tools, "{names:?}");
}

#[test]
fn ingest_help_lists_its_four_subcommands() {
    // R-768
    let names = names_of(&["ingest", "--help"]);
    for sub in ["tick", "derive", "status", "probe"] {
        assert!(names.iter().any(|n| n == sub), "`{sub}` missing: {names:?}");
    }
}

#[test]
fn agent_help_lists_its_five_subcommands() {
    // R-768
    let names = names_of(&["agent", "--help"]);
    for sub in ["id", "doctor", "propose", "verify", "report"] {
        assert!(names.iter().any(|n| n == sub), "`{sub}` missing: {names:?}");
    }
}

#[test]
fn tools_help_lists_list() {
    // R-768, R99
    let names = names_of(&["tools", "--help"]);
    assert!(names.iter().any(|n| n == "list"), "{names:?}");
}

#[test]
fn unknown_subcommand_of_a_new_command_exits_two() {
    // R-768 negative: only the listed subcommands exist
    for args in [
        ["ingest", "frobnicate"],
        ["agent", "frobnicate"],
        ["tools", "frobnicate"],
    ] {
        let out = trader(&args);
        assert_eq!(out.status.code(), Some(2), "{args:?}");
    }
}
