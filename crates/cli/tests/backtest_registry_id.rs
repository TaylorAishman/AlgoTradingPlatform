//! R-766 (D-140, D-139): `backtest run --strategy` accepts a registry ID, prints the landed
//! result lines, prints `survivorship_biased` for a `Stock` tool and records the family of R-847.
//! Digest: backtest-methodology (survivorship bias of a current-constituents universe).

mod common;

use common::offline::{env, run, Env};
use common::{stderr, stdout};
use pt_store::db::Store;
use pt_strategy::registry::{self, UniverseKind};
use std::process::Output;

const ARGS: [&str; 4] = ["--from", "2024-03-01", "--to", "2024-12-30"];

/// The offline fixture with `S1` and `S2` as stocks (both are in `[[universe]]`).
fn stock_env() -> Env {
    let e = env();
    let mut text = std::fs::read_to_string(&e.cfg).unwrap();
    for (symbol, cik) in [("S1", "1001"), ("S2", "1002")] {
        text.push_str(&format!(
            "\n[[stocks]]\nsymbol = \"{symbol}\"\ncik = \"{cik}\"\nsic = 3571\n"
        ));
    }
    std::fs::write(&e.cfg, text).unwrap();
    e
}

fn backtest(e: &Env, strategy: &str) -> Output {
    let mut args = vec!["backtest", "run", "--strategy", strategy];
    args.extend(ARGS);
    run(e, &args)
}

fn lines(out: &Output) -> Vec<String> {
    stdout(out).lines().map(str::to_owned).collect()
}

/// The value after `key ` on the line that starts with it.
fn value(out: &Output, key: &str) -> String {
    let prefix = format!("{key} ");
    lines(out)
        .iter()
        .find_map(|l| l.strip_prefix(&prefix).map(str::to_owned))
        .unwrap_or_else(|| panic!("no `{key}` line in: {}", stdout(out)))
}

fn store(e: &Env) -> Store {
    Store::open(&e.dir.path().join("test.sqlite")).unwrap()
}

#[test]
fn sma10_prints_the_landed_lines_without_a_survivorship_line_and_records_its_family() {
    // R-766: `--strategy sma10-v1` exits 0, family sma10-v1
    let e = env();
    let out = backtest(&e, "sma10-v1");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let keys: Vec<String> = lines(&out)
        .iter()
        .map(|l| l.split(' ').next().unwrap().to_owned())
        .collect();
    assert_eq!(
        keys,
        [
            "run", "capital", "source", "trial", "sharpe", "cagr", "vol", "drawdown", "turnover",
            "cost", "borrow", "dsr", "trials"
        ]
    );
    assert_eq!(value(&out, "trials"), "1");
    let s = store(&e);
    assert_eq!(s.backtest_family(1).unwrap(), "sma10-v1");
    let trials = s.trials("sma10-v1").unwrap();
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].trial_hash, value(&out, "trial"));
    assert_eq!(trials[0].runs, 1);
}

#[test]
fn alpha101_prints_survivorship_biased_and_records_the_labelled_family() {
    // R-766, R-847: family alpha101-101-v1+survivorship-biased, no trial under the plain family
    let e = stock_env();
    let out = backtest(&e, "alpha101-101-v1");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    assert_eq!(
        lines(&out)
            .iter()
            .filter(|l| *l == "survivorship_biased")
            .count(),
        1,
        "stdout: {}",
        stdout(&out)
    );
    assert_eq!(value(&out, "trials"), "1");
    let s = store(&e);
    let family = "alpha101-101-v1+survivorship-biased";
    assert_eq!(s.backtest_family(1).unwrap(), family);
    let trials = s.trials(family).unwrap();
    assert_eq!(trials.len(), 1);
    assert_eq!(trials[0].trial_hash, value(&out, "trial"));
    assert!(s.trials("alpha101-101-v1").unwrap().is_empty());
}

#[test]
fn every_registry_id_runs_and_only_a_stock_tool_prints_survivorship_biased() {
    // R-766, R-847: all sixteen IDs; family by kind
    let e = stock_env();
    for (i, id) in registry::IDS.iter().enumerate() {
        let out = backtest(&e, id);
        assert_eq!(out.status.code(), Some(0), "{id}: {}", stderr(&out));
        let stock = registry::kind(id) == Some(UniverseKind::Stock);
        let printed = lines(&out).iter().any(|l| l == "survivorship_biased");
        assert_eq!(printed, stock, "{id}: {}", stdout(&out));
        assert_eq!(value(&out, "run"), (i + 1).to_string(), "{id}");
        let family = if stock {
            format!("{id}+survivorship-biased")
        } else {
            (*id).to_string()
        };
        let run_id = i64::try_from(i + 1).unwrap();
        assert_eq!(store(&e).backtest_family(run_id).unwrap(), family, "{id}");
        assert_eq!(value(&out, "trials"), "1", "{id}");
    }
}

#[test]
fn tsmom_and_benchmark_keep_their_landed_output_and_families() {
    // R-766: `tsmom` and `benchmark` print what they printed before
    let e = env();
    for (name, family) in [("tsmom", "tsmom-v1"), ("benchmark", "bh-volscaled-v1")] {
        let out = backtest(&e, name);
        assert_eq!(out.status.code(), Some(0), "{name}: {}", stderr(&out));
        assert_eq!(lines(&out).len(), 13, "{name}: {}", stdout(&out));
        assert!(!stdout(&out).contains("survivorship_biased"), "{name}");
        assert_eq!(value(&out, "trials"), "1", "{name}");
        let trials = store(&e).trials(family).unwrap();
        assert_eq!(trials.len(), 1, "{name}");
        assert_eq!(trials[0].trial_hash, value(&out, "trial"), "{name}");
    }
}

#[test]
fn unknown_strategy_exits_one_with_the_quoted_name_and_stores_nothing() {
    // R-766: `--strategy nope` exits 1 with `unknown strategy "nope"`
    let e = env();
    let out = backtest(&e, "nope");
    assert_eq!(out.status.code(), Some(1), "stdout: {}", stdout(&out));
    assert_eq!(stdout(&out), "");
    let err = stderr(&out);
    let all: Vec<&str> = err.lines().filter(|l| !l.trim().is_empty()).collect();
    assert_eq!(all.len(), 1, "stderr: {err}");
    let v: serde_json::Value = serde_json::from_str(all[0]).unwrap();
    assert_eq!(v["level"], "error", "{err}");
    // The wrapper prefix (`invalid validation input: `) is the landed one; the text is exact.
    assert!(
        v["message"]
            .as_str()
            .unwrap()
            .ends_with("unknown strategy \"nope\""),
        "{err}"
    );
    assert!(store(&e).trials("nope").unwrap().is_empty());
}

#[test]
fn a_labelled_family_is_no_strategy_id() {
    // R-766, R-847: the label is not part of an ID
    let e = stock_env();
    let out = backtest(&e, "alpha101-101-v1+survivorship-biased");
    assert_eq!(out.status.code(), Some(1), "stdout: {}", stdout(&out));
    assert_eq!(stdout(&out), "");
    assert!(
        stderr(&out).contains("unknown strategy \\\"alpha101-101-v1+survivorship-biased\\\""),
        "stderr: {}",
        stderr(&out)
    );
}
