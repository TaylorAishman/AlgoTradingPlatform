//! The schedule line of `deploy/cron.example` creates its log directory (R-665); its header
//! says where `trader` reads the keys and the webhook (R-666).

use std::fs;
use std::path::PathBuf;

const SCHEDULE_COMMAND: &str = "cd /home/you/paper-trader && mkdir -p var && /usr/local/bin/trader run --if-due >> var/run.log 2>&1";

/// The one line of `deploy/cron.example` that starts with `*/15 * * * *`.
fn schedule_line() -> String {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../deploy/cron.example");
    let text =
        fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()));
    let lines: Vec<&str> = text
        .lines()
        .filter(|l| l.starts_with("*/15 * * * *"))
        .collect();
    assert_eq!(lines.len(), 1, "expected one schedule line: {lines:?}");
    lines[0].to_string()
}

/// The schedule line after its five time fields and the space that follows them.
fn schedule_command() -> String {
    let line = schedule_line();
    line.strip_prefix("*/15 * * * * ")
        .unwrap_or_else(|| panic!("no command after the time fields: {line}"))
        .to_string()
}

// R-665: the schedule command as text (D-118).
#[test]
fn schedule_command_creates_var_before_the_redirect() {
    assert_eq!(schedule_command(), SCHEDULE_COMMAND);
}

// R-665: cron ends the command at a `%`.
#[test]
fn schedule_line_holds_no_percent_sign() {
    let line = schedule_line();
    assert!(!line.contains('%'), "schedule line holds a %: {line}");
}

#[cfg(unix)]
mod shell {
    use super::schedule_command;
    use std::fs;
    use std::path::Path;
    use std::process::{Command, Output};

    /// The schedule command with the directory and the program replaced, run by `/bin/sh -c`.
    fn run_in(dir: &Path, program: &str) -> Output {
        let command = schedule_command()
            .replace("/home/you/paper-trader", dir.to_str().expect("utf-8 path"))
            .replace("/usr/local/bin/trader", program);
        Command::new("/bin/sh")
            .arg("-c")
            .arg(command)
            .output()
            .expect("start /bin/sh")
    }

    // R-665: an empty scratch directory.
    #[test]
    fn schedule_command_in_an_empty_directory_logs_the_run() {
        let s = tempfile::tempdir().expect("tempdir");
        let out = run_in(s.path(), "echo");
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let log = fs::read_to_string(s.path().join("var/run.log")).expect("run.log");
        assert_eq!(log, "run --if-due\n");
    }

    // R-665 edge case: second run in the same directory appends.
    #[test]
    fn schedule_command_run_twice_appends_to_the_log() {
        let s = tempfile::tempdir().expect("tempdir");
        assert_eq!(run_in(s.path(), "echo").status.code(), Some(0));
        let out = run_in(s.path(), "echo");
        assert_eq!(out.status.code(), Some(0), "{out:?}");
        let log = fs::read_to_string(s.path().join("var/run.log")).expect("run.log");
        assert_eq!(log, "run --if-due\nrun --if-due\n");
    }

    // R-665 edge case: a failing program gives a non-zero exit, `var` exists, log empty.
    #[test]
    fn schedule_command_with_a_failing_program_exits_non_zero_and_leaves_an_empty_log() {
        let s = tempfile::tempdir().expect("tempdir");
        let out = run_in(s.path(), "false");
        assert_ne!(out.status.code(), Some(0), "{out:?}");
        assert!(s.path().join("var").is_dir(), "var is not a directory");
        let log = fs::read_to_string(s.path().join("var/run.log")).expect("run.log");
        assert_eq!(log, "");
    }
}

const KEYS_LINE: &str =
    "# trader reads the API keys itself from the file that PT_SECRETS_FILE names.";
const WEBHOOK_LINE: &str =
    "# trader reads the alert webhook from the owner file (alert_webhook_url).";

/// The lines of `deploy/cron.example`, without their line ends.
fn cron_lines() -> Vec<String> {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../deploy/cron.example");
    fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("cannot read {}: {e}", path.display()))
        .lines()
        .map(str::to_string)
        .collect()
}

/// Index of the one line that starts with `PT_CONFIG=`.
fn config_line_index(lines: &[String]) -> usize {
    let found: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i].starts_with("PT_CONFIG="))
        .collect();
    assert_eq!(found.len(), 1, "expected one PT_CONFIG= line: {found:?}");
    found[0]
}

// R-666: no comment line holds `source` in any letter case.
#[test]
fn no_comment_line_holds_source() {
    let bad: Vec<String> = cron_lines()
        .into_iter()
        .filter(|l| l.starts_with('#') && l.to_lowercase().contains("source"))
        .collect();
    assert!(bad.is_empty(), "comment lines hold `source`: {bad:?}");
}

// R-666 and its edge case: each header line occurs once, byte for byte.
#[test]
fn header_names_the_keys_file_once_before_pt_config() {
    let lines = cron_lines();
    let at: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i] == KEYS_LINE)
        .collect();
    assert_eq!(at.len(), 1, "keys line count: {at:?}");
    assert!(
        at[0] < config_line_index(&lines),
        "keys line after PT_CONFIG="
    );
}

// R-666 and its edge case: each header line occurs once, byte for byte.
#[test]
fn header_names_the_webhook_owner_file_once_before_pt_config() {
    let lines = cron_lines();
    let at: Vec<usize> = (0..lines.len())
        .filter(|&i| lines[i] == WEBHOOK_LINE)
        .collect();
    assert_eq!(at.len(), 1, "webhook line count: {at:?}");
    assert!(
        at[0] < config_line_index(&lines),
        "webhook line after PT_CONFIG="
    );
}

// R-666: the file holds none of the five forbidden texts in any letter case.
#[test]
fn file_holds_no_url_or_key_assignment_text() {
    let text = cron_lines().join("\n").to_lowercase();
    for forbidden in [
        "http://",
        "https://",
        "apca_api_key_id=",
        "apca_api_secret_key=",
        "webhook_url=",
    ] {
        assert!(!text.contains(forbidden), "file holds {forbidden}");
    }
}
