//! The trial of the agent report: no baseline is registered, and a session count that does not
//! fit in `u32` is refused before any file action (R-1070, R-1071, D-154, D-362, D-372,
//! decisions.md Revision 26 A3 and A4, Arch 6.12). Test-only pins of behaviour already built.

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::agent::{agent_config, seeded_store, AGENT};
use pt_config::config::Config;
use pt_store::db::Store;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report, AgentEval};
use pt_validate::error::ValidateError;

/// A directory of its own under the system temporary directory, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let path = std::env::temp_dir().join(format!(
            "pt-validate-trial-pins-{}-{name}",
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

/// The families a baseline could be registered under (R-1070).
const BASELINE_FAMILIES: [&str; 4] = ["bh-volscaled-v1", "tsmom-v1", "static-blend", "benchmark"];

fn base_eval(store: &Store, cfg: &Config) -> AgentEval {
    evaluate_agent(store, cfg, AGENT).expect("evaluation")
}

fn assert_no_baseline_row(store: &Store) {
    for family in BASELINE_FAMILIES {
        assert_eq!(store.trials(family).unwrap(), vec![], "family {family}");
    }
}

// R-1070 (1), D-372: one report registers the agent only, under no baseline family.
#[test]
fn one_report_registers_only_the_agent_row() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let eval = base_eval(&st, &cfg);
    let dir = Dir::new("one");
    write_agent_report(&st, &cfg, &eval, &dir.path().join("out")).unwrap();
    let rows = st.trials("agent").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].trial_hash, AGENT);
    assert_eq!(rows[0].runs, 1);
    assert_no_baseline_row(&st);
}

// R-1070 (2): a second report into the same directory counts a run, still no baseline row.
#[test]
fn a_second_report_registers_no_baseline_and_counts_two_runs() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let eval = base_eval(&st, &cfg);
    let dir = Dir::new("two");
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    assert_no_baseline_row(&st);
    let rows = st.trials("agent").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].trial_hash, AGENT);
    assert_eq!(rows[0].runs, 2);
}

// R-1071 (1), D-362, A4: one above u32::MAX is refused before the directory is created and
// before a trial is registered.
#[test]
fn a_session_count_above_u32_max_is_refused_before_any_file_action() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let mut eval = base_eval(&st, &cfg);
    eval.scored_sessions = 4_294_967_296;
    let dir = Dir::new("over");
    let out = dir.path().join("new");
    let err = write_agent_report(&st, &cfg, &eval, &out).unwrap_err();
    assert!(matches!(err, ValidateError::Invalid(_)), "{err:?}");
    assert!(
        err.to_string()
            .ends_with("4294967296 scored sessions do not fit in u32"),
        "{err}"
    );
    assert!(!out.exists(), "no file action before the refusal");
    assert_eq!(st.trials("agent").unwrap(), vec![]);
}

// R-1071 (2): u32::MAX itself is registered as `n_obs`.
#[test]
fn a_session_count_of_u32_max_is_registered() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let mut eval = base_eval(&st, &cfg);
    eval.scored_sessions = 4_294_967_295;
    let dir = Dir::new("max");
    write_agent_report(&st, &cfg, &eval, &dir.path().join("max")).unwrap();
    let rows = st.trials("agent").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].trial_hash, AGENT);
    assert_eq!(rows[0].n_obs, 4_294_967_295);
}
