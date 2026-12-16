//! The agent as one trial of family `agent` (R-852, D-154, D-351, D-356, S155-D06).

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::agent::{agent_config, seeded_store, AGENT};
use common::date;
use pt_config::config::Config;
use pt_store::db::Store;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report, AgentEval};

/// A directory of its own under the system temporary directory, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let path =
            std::env::temp_dir().join(format!("pt-validate-trial-{}-{name}", std::process::id()));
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

/// The stored Sharpe is the reported f64 read back from SQLite; 1e-12 is far below any
/// difference between two distinct Sharpe values of the fixture (ST-28).
const SHARPE_TOLERANCE: f64 = 1e-12;

fn evaluation(store: &Store, cfg: &Config) -> AgentEval {
    evaluate_agent(store, cfg, AGENT).expect("evaluation")
}

// R-852, Arch 6.12: one report registers one row; `n_obs` is the 9 scored sessions of the
// base rows, `sharpe` the reported value (per period), the baselines are not registered.
#[test]
fn one_report_registers_the_agent_with_its_sessions_and_sharpe() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let eval = evaluation(&st, &cfg);
    let sharpe = eval.sharpe.expect("a Sharpe on nine sessions");
    assert!(sharpe.abs() > SHARPE_TOLERANCE, "sharpe {sharpe}");
    let dir = Dir::new("one");
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    let rows = st.trials("agent").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].family, "agent");
    assert_eq!(rows[0].trial_hash, AGENT);
    assert_eq!(rows[0].n_obs, 9);
    assert_eq!(rows[0].runs, 1);
    assert!(
        (rows[0].sharpe - sharpe).abs() <= SHARPE_TOLERANCE,
        "stored {} reported {sharpe}",
        rows[0].sharpe
    );
    assert_eq!(st.trials("bh-volscaled-v1").unwrap(), vec![]);
    assert_eq!(st.trials("static-blend").unwrap(), vec![]);
}

// R-852: a second report leaves one row with `runs == 2`.
#[test]
fn a_second_report_counts_a_second_run_of_the_same_trial() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let eval = evaluation(&st, &cfg);
    let dir = Dir::new("two");
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    let rows = st.trials("agent").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].trial_hash, AGENT);
    assert_eq!(rows[0].runs, 2);
    assert_eq!(rows[0].n_obs, 9);
}

// R-852: with no scored session no trial is registered, and the report is still written.
#[test]
fn no_scored_session_registers_no_trial() {
    let st = seeded_store();
    let mut cfg = agent_config("2024-01-31");
    cfg.model.training_cutoff = Some(date(2024, 3, 8));
    let eval = evaluation(&st, &cfg);
    assert_eq!(eval.scored_sessions, 0);
    assert_eq!(eval.sharpe, None);
    let dir = Dir::new("none");
    let path = write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    assert!(path.is_file());
    assert_eq!(st.trials("agent").unwrap(), vec![]);
}

// R-852, decisions.md Revision 25 A12: the trial is registered after both renames, so a
// failed write registers nothing and the retry counts one run.
#[test]
fn a_failed_write_registers_nothing_and_the_retry_counts_one_run() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let eval = evaluation(&st, &cfg);
    let dir = Dir::new("failed");
    // A directory where the Markdown file goes: the rename of the second file fails.
    fs::create_dir(dir.path().join("agent-report.md")).unwrap();
    let failed = write_agent_report(&st, &cfg, &eval, dir.path());
    assert!(failed.is_err(), "the write must fail: {failed:?}");
    assert_eq!(st.trials("agent").unwrap(), vec![]);
    fs::remove_dir_all(dir.path().join("agent-report.md")).unwrap();
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    let rows = st.trials("agent").unwrap();
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].runs, 1);
    assert_eq!(rows[0].n_obs, 9);
}

// R-852: an output path that is a file fails before any rename and registers nothing.
#[test]
fn an_unwritable_output_directory_registers_nothing() {
    let st = seeded_store();
    let cfg = agent_config("2024-01-31");
    let eval = evaluation(&st, &cfg);
    let dir = Dir::new("file");
    let blocker = dir.path().join("not-a-dir");
    fs::write(&blocker, b"x").unwrap();
    assert!(write_agent_report(&st, &cfg, &eval, &blocker).is_err());
    assert_eq!(st.trials("agent").unwrap(), vec![]);
}
