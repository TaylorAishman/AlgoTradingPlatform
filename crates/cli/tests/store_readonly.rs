//! R-658 (D-109): the four read-only commands fail with `opening store` and create
//! nothing when the directory of the store is missing; `Store::open(` is called
//! exactly six times in `crates/cli/src`. Pins behaviour as built.

mod common;

use common::offline::{run, Env};
use common::{stderr, stdout};
use std::fmt::Write as _;
use std::path::{Path, PathBuf};
use std::process::Output;

/// The missing-directory config: the keys the offline fixture writes, with
/// `run.db_path` inside `<dir>/missing`, which does not exist.
fn missing_env() -> (Env, PathBuf) {
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let db = dir.path().join("missing").join("pt.sqlite");
    let mut text = String::new();
    for sym in ["S1", "S2", "S3", "S4", "S5"] {
        write!(
            text,
            "[[universe]]\nsymbol = \"{sym}\"\nasset_class = \"equity\"\nshortable = true\n\n"
        )
        .unwrap();
    }
    write!(
        text,
        "[data]\nfeed = \"csv:synth\"\n\n\
         [strategy]\nlookback_months = [1]\nvol_min_obs = 10\nvol_max_obs = 40\n\n\
         [sizing]\nmax_weight = 0.3\n\n\
         [risk]\nmax_order_notional = 1000000\n\n\
         [run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        db.display(),
        dir.path().join("reports").display()
    )
    .unwrap();
    let cfg = dir.path().join("cfg.toml");
    std::fs::write(&cfg, text).unwrap();
    (Env { dir, home, cfg }, db)
}

/// Asserts exit 1, empty stdout, an `opening store <db>` error as the last stderr
/// line, and that `<dir>/missing` still does not exist. Returns the message.
fn assert_refused(e: &Env, db: &Path, out: &Output) -> String {
    assert_eq!(out.status.code(), Some(1), "stderr: {}", stderr(out));
    assert_eq!(stdout(out), "");
    let err = stderr(out);
    let last = err.lines().last().expect("a stderr line");
    let v: serde_json::Value = serde_json::from_str(last).expect("last stderr line is JSON");
    assert_eq!(v["level"], "error", "{last}");
    let msg = v["message"].as_str().expect("message is a string");
    let want = format!("opening store {}", db.display());
    assert!(msg.starts_with(&want), "message {msg:?} vs {want:?}");
    assert!(!e.dir.path().join("missing").exists());
    msg.to_string()
}

fn check(args: &[&str]) {
    let (e, db) = missing_env();
    assert!(!e.dir.path().join("missing").exists());
    let out = run(&e, args);
    assert_refused(&e, &db, &out);
}

#[test]
fn backtest_crosscheck_with_missing_store_directory_fails_and_creates_nothing() {
    // R-658
    check(&[
        "backtest",
        "crosscheck",
        "--from",
        "2024-03-01",
        "--to",
        "2024-12-30",
    ]);
}

#[test]
fn validate_dsr_with_missing_store_directory_fails_and_creates_nothing() {
    // R-658
    check(&["validate", "dsr", "--run", "1"]);
}

#[test]
fn validate_pbo_with_missing_store_directory_fails_and_creates_nothing() {
    // R-658
    check(&["validate", "pbo", "--runs", "1,2"]);
}

#[test]
fn validate_benchmark_with_missing_store_directory_fails_and_creates_nothing() {
    // R-658
    check(&[
        "validate",
        "benchmark",
        "--run",
        "1",
        "--benchmark-run",
        "2",
    ]);
}

#[test]
fn validate_dsr_run_twice_gives_the_same_refusal_and_still_creates_nothing() {
    // R-658 edge case: second run
    let (e, db) = missing_env();
    let args = ["validate", "dsr", "--run", "1"];
    let first = run(&e, &args);
    let m1 = assert_refused(&e, &db, &first);
    let second = run(&e, &args);
    let m2 = assert_refused(&e, &db, &second);
    assert_eq!(first.status.code(), second.status.code());
    assert_eq!(m1, m2);
}

fn rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    for entry in std::fs::read_dir(dir).unwrap() {
        let p = entry.unwrap().path();
        if p.is_dir() {
            rs_files(&p, out);
        } else if p.extension().is_some_and(|x| x == "rs") {
            out.push(p);
        }
    }
}

#[test]
fn store_open_is_called_six_times_across_the_cli_sources() {
    // R-658 (D-109): one in wiring, one in cmd_backtest, three in cmd_validate, one in cmd_config.
    let needle = ["Store", "::open("].concat();
    let mut files = Vec::new();
    rs_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    let mut counts: Vec<(String, usize)> = Vec::new();
    for f in files {
        let text: String = std::fs::read_to_string(&f)
            .unwrap()
            .chars()
            .filter(|c| !c.is_whitespace())
            .collect();
        let n = text.matches(needle.as_str()).count();
        if n > 0 {
            counts.push((f.file_name().unwrap().to_string_lossy().into_owned(), n));
        }
    }
    counts.sort();
    let want: Vec<(String, usize)> = [
        ("cmd_backtest.rs", 1),
        ("cmd_config.rs", 1),
        ("cmd_validate.rs", 3),
        ("wiring.rs", 1),
    ]
    .iter()
    .map(|(n, c)| (n.to_string(), *c))
    .collect();
    assert_eq!(counts, want);
}
