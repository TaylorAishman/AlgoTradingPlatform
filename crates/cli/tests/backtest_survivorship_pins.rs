//! R-1040 (D-346, D-139): `backtest run` prints `survivorship_biased` as its fourteenth and last
//! line for a `Stock` tool, after the thirteen result lines, and no line names the family.
//! Digest: backtest-methodology (survivorship bias of a current-constituents universe).

mod common;

use common::offline::{env, run, Env};
use common::{stderr, stdout};
use pt_strategy::registry::{self, UniverseKind};
use std::process::Output;

const THIRTEEN: [&str; 13] = [
    "run", "capital", "source", "trial", "sharpe", "cagr", "vol", "drawdown", "turnover", "cost",
    "borrow", "dsr", "trials",
];

/// The offline fixture with `S1` and `S2` appended as stocks (both are in `[[universe]]`).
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

fn backtest(e: &Env, id: &str) -> Output {
    run(
        e,
        &[
            "backtest",
            "run",
            "--strategy",
            id,
            "--from",
            "2024-03-01",
            "--to",
            "2024-12-30",
        ],
    )
}

fn lines(out: &Output) -> Vec<String> {
    stdout(out).lines().map(str::to_owned).collect()
}

/// The first word of each of the first thirteen lines.
fn first_words(lines: &[String]) -> Vec<&str> {
    lines
        .iter()
        .take(13)
        .map(|l| l.split(' ').next().unwrap())
        .collect()
}

#[test]
fn alpha101_prints_the_thirteen_lines_then_exactly_survivorship_biased() {
    // R-1040 (1)
    let e = stock_env();
    let out = backtest(&e, "alpha101-101-v1");
    assert_eq!(out.status.code(), Some(0), "stderr: {}", stderr(&out));
    let l = lines(&out);
    assert_eq!(l.len(), 14, "stdout: {}", stdout(&out));
    assert_eq!(first_words(&l), THIRTEEN);
    assert_eq!(l[13], "survivorship_biased");
}

#[test]
fn every_registry_id_prints_fourteen_lines_for_a_stock_tool_and_thirteen_otherwise() {
    // R-1040 (2), (3): IDS order on one fixture; no line starts with `family`
    let e = stock_env();
    for id in registry::IDS {
        let out = backtest(&e, id);
        assert_eq!(out.status.code(), Some(0), "{id}: {}", stderr(&out));
        let l = lines(&out);
        let stock = registry::kind(id) == Some(UniverseKind::Stock);
        assert_eq!(
            l.len(),
            if stock { 14 } else { 13 },
            "{id}: {}",
            stdout(&out)
        );
        assert_eq!(first_words(&l), THIRTEEN, "{id}");
        if stock {
            assert_eq!(l[13], "survivorship_biased", "{id}");
        }
        assert!(
            l.iter().all(|x| !x.starts_with("family")),
            "{id}: {}",
            stdout(&out)
        );
    }
}

#[test]
fn an_unknown_strategy_prints_no_result_line() {
    // R-1040 negative: a refused strategy prints neither the thirteen nor the survivorship line
    let e = stock_env();
    let out = backtest(&e, "nope");
    assert_eq!(out.status.code(), Some(1), "stdout: {}", stdout(&out));
    assert_eq!(stdout(&out), "");
}
