//! The report files: a missing or unwritable `out_dir`, more proposals than scored sessions, and
//! the order of the two files and of the trial (R-1067, R-1068, R-1069, Revision 25 A10 to A12,
//! Q-R50, D-362, D-154, Arch 6.12). Test-only pins of behaviour already built.

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use common::agent::{agent_config, seeded_store, AGENT};
use pt_config::config::Config;
use pt_store::db::Store;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report, AgentEval};
use pt_validate::error::ValidateError;
use serde_json::Value;

/// A directory of its own under the system temporary directory, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let path = std::env::temp_dir().join(format!(
            "pt-validate-file-pins-{}-{name}",
            std::process::id()
        ));
        let _ = fs::remove_dir_all(&path);
        fs::create_dir_all(&path).expect("temporary directory");
        Dir(path)
    }

    fn path(&self) -> &Path {
        &self.0
    }
}

impl Drop for Dir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn config() -> Config {
    let mut cfg = agent_config("2024-01-31");
    cfg.agent.signoff_min_sessions = 9;
    cfg.agent.signoff_max_invalid_fraction = rust_decimal::Decimal::new(5, 2);
    cfg
}

fn base_eval(store: &Store, cfg: &Config) -> AgentEval {
    evaluate_agent(store, cfg, AGENT).expect("evaluation")
}

/// The names of the entries of `dir` that end in `.tmp`.
fn temporary_entries(dir: &Path) -> Vec<String> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .filter(|name| name.ends_with(".tmp"))
        .collect()
}

/// Every file directly in `dir`, by name, with its bytes.
fn snapshot(dir: &Path) -> BTreeMap<String, Vec<u8>> {
    fs::read_dir(dir)
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().to_string_lossy().into_owned(),
                fs::read(e.path()).unwrap(),
            )
        })
        .collect()
}

// R-1067 (1): a missing out_dir and its parents are created.
#[test]
fn a_missing_out_dir_and_its_parents_are_created() {
    let st = seeded_store();
    let cfg = config();
    let eval = base_eval(&st, &cfg);
    let dir = Dir::new("parents");
    let out = dir.path().join("a").join("b");
    assert!(!dir.path().join("a").exists());
    let path = write_agent_report(&st, &cfg, &eval, &out).unwrap();
    assert_eq!(path, out.join("agent-report.json"));
    assert!(path.is_file());
    assert!(out.join("agent-report.md").is_file());
}

// R-1067 (2), Q-R50: out_dir a regular file gives Invalid `create <dir>: ...`, file unchanged.
#[test]
fn an_out_dir_that_is_a_regular_file_is_invalid_and_left_unchanged() {
    let st = seeded_store();
    let cfg = config();
    let eval = base_eval(&st, &cfg);
    let dir = Dir::new("file-out");
    let out = dir.path().join("out");
    fs::write(&out, "x").unwrap();
    let err = write_agent_report(&st, &cfg, &eval, &out).unwrap_err();
    let ValidateError::Invalid(message) = &err else {
        panic!("expected Invalid, got {err:?}");
    };
    assert!(
        message.starts_with(&format!("create {}: ", out.display())),
        "{message}"
    );
    assert_eq!(fs::read_to_string(&out).unwrap(), "x");
    assert!(st.trials("agent").unwrap().is_empty());
}

// R-1068 (1): more proposals than scored sessions is refused before any file action.
#[test]
fn more_proposals_than_sessions_is_invalid_before_creating_the_directory() {
    let st = seeded_store();
    let cfg = config();
    let mut eval = base_eval(&st, &cfg);
    assert_eq!(eval.scored_sessions, 9);
    eval.proposals = 10;
    let dir = Dir::new("excess");
    let out = dir.path().join("new");
    let err = write_agent_report(&st, &cfg, &eval, &out).unwrap_err();
    let ValidateError::Invalid(_) = &err else {
        panic!("expected Invalid, got {err:?}");
    };
    assert!(
        err.to_string()
            .ends_with("10 proposals exceed 9 scored sessions"),
        "{err}"
    );
    assert!(!out.exists());
    assert!(st.trials("agent").unwrap().is_empty());
}

// R-1068 (2): the refusal after a first call leaves every file byte for byte, and no temp file.
#[test]
fn more_proposals_than_sessions_leaves_the_files_of_a_first_call_unchanged() {
    let st = seeded_store();
    let cfg = config();
    let eval = base_eval(&st, &cfg);
    let dir = Dir::new("excess-second");
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    let first = snapshot(dir.path());
    assert_eq!(
        first.keys().cloned().collect::<Vec<_>>(),
        vec![
            "agent-report.json".to_string(),
            "agent-report.md".to_string()
        ]
    );
    let mut bad = eval.clone();
    bad.proposals = 10;
    let err = write_agent_report(&st, &cfg, &bad, dir.path()).unwrap_err();
    let ValidateError::Invalid(_) = &err else {
        panic!("expected Invalid, got {err:?}");
    };
    assert!(
        err.to_string()
            .ends_with("10 proposals exceed 9 scored sessions"),
        "{err}"
    );
    assert_eq!(snapshot(dir.path()), first);
    assert_eq!(temporary_entries(dir.path()), Vec::<String>::new());
}

// R-1069 (1), Q-R50: the JSON is replaced first; a failing markdown leaves no trial and no temp.
#[test]
fn a_directory_named_as_the_markdown_fails_after_the_json_and_registers_no_trial() {
    let st = seeded_store();
    let cfg = config();
    let mut eval = base_eval(&st, &cfg);
    eval.bundle_mismatches = 3;
    let dir = Dir::new("md-dir");
    let md = dir.path().join("agent-report.md");
    fs::create_dir(&md).unwrap();
    fs::write(md.join("keep.txt"), "kept").unwrap();
    let err = write_agent_report(&st, &cfg, &eval, dir.path()).unwrap_err();
    let ValidateError::Invalid(_) = &err else {
        panic!("expected Invalid, got {err:?}");
    };
    let json: Value = serde_json::from_str(
        &fs::read_to_string(dir.path().join("agent-report.json")).expect("the JSON was written"),
    )
    .unwrap();
    assert_eq!(json["bundle_mismatches"], Value::from(3));
    assert!(md.is_dir());
    assert_eq!(fs::read_to_string(md.join("keep.txt")).unwrap(), "kept");
    assert_eq!(fs::read_dir(&md).unwrap().count(), 1);
    assert_eq!(temporary_entries(dir.path()), Vec::<String>::new());
    assert!(st.trials("agent").unwrap().is_empty());
}
