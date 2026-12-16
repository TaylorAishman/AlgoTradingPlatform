//! The markdown agent report written beside the JSON (R-853, D-166, S154-X11, Arch 6.12).

mod common;

use std::fs;
use std::path::{Path, PathBuf};

use common::agent::{agent_config, seeded_store, AGENT};
use common::date;
use pt_config::config::Config;
use pt_validate::agent_eval::{evaluate_agent, write_agent_report};
use rust_decimal::Decimal;

/// A directory of its own under the system temporary directory, removed on drop.
struct Dir(PathBuf);

impl Dir {
    fn new(name: &str) -> Dir {
        let path = std::env::temp_dir().join(format!("pt-validate-{}-{name}", std::process::id()));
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

fn config(min_sessions: u32, max_invalid: Decimal) -> Config {
    let mut cfg = agent_config("2024-01-31");
    cfg.agent.signoff_min_sessions = min_sessions;
    cfg.agent.signoff_max_invalid_fraction = max_invalid;
    cfg
}

/// The cells of the table row whose first cell is `name`.
fn row(md: &str, name: &str) -> Vec<String> {
    let cells: Vec<Vec<String>> = md
        .lines()
        .filter(|l| l.starts_with('|'))
        .map(|l| {
            l.trim_matches('|')
                .split('|')
                .map(|c| c.trim().to_string())
                .collect()
        })
        .filter(|c: &Vec<String>| c[0] == name)
        .collect();
    assert_eq!(cells.len(), 1, "one table row for {name}");
    cells[0].clone()
}

// R-853: the report directory holds the JSON and the markdown, and nothing else.
#[test]
fn both_files_are_written_and_nothing_else() {
    let st = seeded_store();
    let cfg = config(9, Decimal::new(5, 2));
    let eval = evaluate_agent(&st, &cfg, AGENT).expect("evaluation");
    let dir = Dir::new("md-both");
    write_agent_report(&st, &cfg, &eval, dir.path()).expect("report written");
    let md = fs::read_to_string(dir.path().join("agent-report.md")).expect("markdown");
    assert_eq!(md.lines().next(), Some("# Agent report"));
    let mut entries: Vec<String> = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
        .collect();
    entries.sort();
    assert_eq!(entries, ["agent-report.json", "agent-report.md"]);
}

// R-853: writing twice replaces the markdown and leaves no temporary file.
#[test]
fn writing_twice_replaces_the_markdown() {
    let st = seeded_store();
    let cfg = config(9, Decimal::new(5, 2));
    let mut eval = evaluate_agent(&st, &cfg, AGENT).expect("evaluation");
    let dir = Dir::new("md-twice");
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    let md = fs::read_to_string(dir.path().join("agent-report.md")).unwrap();
    eval.bundle_mismatches = 3;
    write_agent_report(&st, &cfg, &eval, dir.path()).unwrap();
    let second = fs::read_to_string(dir.path().join("agent-report.md")).unwrap();
    assert_ne!(second, md);
    assert_eq!(row(&second, "fidelity")[3], "FAIL");
    assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 2);
}

// R-853, A9: the verdict line and the three criterion rows follow the JSON; an absent
// regression is written `-`.
#[test]
fn the_markdown_names_the_verdict_and_each_criterion() {
    let st = seeded_store();
    let pass_cfg = config(9, Decimal::new(5, 2));
    let fail_cfg = config(10, Decimal::new(5, 2));
    let mut none_cfg = config(1, Decimal::ONE);
    none_cfg.model.training_cutoff = Some(date(2024, 3, 8));
    let mut mds = Vec::new();
    for (cfg, name) in [
        (&pass_cfg, "md-pass"),
        (&fail_cfg, "md-fail"),
        (&none_cfg, "md-none"),
    ] {
        let eval = evaluate_agent(&st, cfg, AGENT).expect("evaluation");
        let dir = Dir::new(name);
        write_agent_report(&st, cfg, &eval, dir.path()).expect("report written");
        mds.push(fs::read_to_string(dir.path().join("agent-report.md")).expect("markdown"));
    }
    let [pass, fail, none] = [&mds[0], &mds[1], &mds[2]];
    assert!(pass.lines().any(|l| l == "Verdict: PASS"));
    for name in ["sessions", "fidelity", "validity"] {
        assert_eq!(row(pass, name)[3], "PASS", "{name}");
    }
    assert!(fail.lines().any(|l| l == "Verdict: FAIL"));
    assert_eq!(row(fail, "sessions")[3], "FAIL");
    assert_eq!(row(fail, "fidelity")[3], "PASS");
    assert_eq!(row(fail, "validity")[3], "PASS");
    assert!(none.lines().any(|l| l == "Verdict: FAIL"));
    for name in ["vs_benchmark", "vs_static_blend"] {
        assert!(row(none, name)[1..].iter().all(|c| c == "-"), "{name}");
    }
}
