//! R-737: `execute` answers `regime` with the run-length summary of the last 504 daily returns
//! (D-152, D-185, S143-D03, S143-C05; research-signals-portfolio card; Arch 6.8 `regime`).

use std::collections::BTreeSet;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::{HistoryView, MemoryView};
use pt_stats::changepoint::{bocpd, BocpdParams};
use pt_store::db::Store;
use serde_json::Value;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";

/// Both sides run the same function on the same returns, so the values agree to rounding only.
const TOL: f64 = 1e-12;
/// R-737 states tail mass 0.0001.
const TAIL_MASS: f64 = 0.0001;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn sym(text: &str) -> Symbol {
    Symbol::new(text).expect("a symbol")
}

fn run(config: &str, view: &dyn HistoryView, symbol: &str) -> String {
    let cfg: Config = parse(config).expect("the config parses");
    let store = Store::open_in_memory().expect("a store");
    let allocatable = BTreeSet::new();
    let env = ToolEnv {
        store: &store,
        cfg: &cfg,
        view,
        allocatable: &allocatable,
        session: day("2024-03-01"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    execute(
        &ToolCall::Regime {
            symbol: sym(symbol),
        },
        &env,
    )
}

/// Return of day `i`: quiet for the first 300 days, then turbulent; signs and sizes vary.
fn step(i: i64) -> f64 {
    let size = if i < 300 { 0.002 } else { 0.015 };
    let sign = if i % 3 == 0 { -1.0 } else { 1.0 };
    sign * (size + (i % 7) as f64 * 0.0005)
}

/// `n` SPY closes ending on the session 2024-03-01, one per calendar day.
fn closes(n: i64) -> Vec<(NaiveDate, f64)> {
    let first = day("2024-03-01") - Duration::days(n - 1);
    (0..n)
        .scan(100.0, |close, i| {
            if i > 0 {
                *close *= 1.0 + step(i);
            }
            Some((first + Duration::days(i), *close))
        })
        .collect()
}

fn view_of(closes: &[(NaiveDate, f64)]) -> MemoryView {
    let mut view = MemoryView::new();
    closes
        .iter()
        .for_each(|(date, close)| view.push_adj_close(&sym("SPY"), *date, *close));
    view
}

/// The summary of `bocpd` on the simple returns of `closes`, with lambda given and the default
/// `tools.bocpd_a` 1 and `tools.bocpd_b` 0.0001.
fn expected(closes: &[(NaiveDate, f64)], lambda: f64) -> pt_stats::changepoint::RunLengthSummary {
    expected_with(closes, lambda, 1.0, 0.0001)
}

/// The summary of `bocpd` on the simple returns of `closes`, with lambda, a and b given.
fn expected_with(
    closes: &[(NaiveDate, f64)],
    lambda: f64,
    a: f64,
    b: f64,
) -> pt_stats::changepoint::RunLengthSummary {
    let returns: Vec<f64> = closes.windows(2).map(|w| w[1].1 / w[0].1 - 1.0).collect();
    let params = BocpdParams {
        lambda,
        a,
        b,
        tail_mass: TAIL_MASS,
    };
    bocpd(&returns, &params).expect("the returns are in the domain")
}

fn answer(config: &str, view: &MemoryView) -> Value {
    let text = run(config, view, "SPY");
    serde_json::from_str(&text).expect("the answer is JSON")
}

fn assert_close(value: &Value, key: &str, want: f64) {
    let got = value[key].as_f64().expect("a number");
    assert!((got - want).abs() <= TOL, "{key}: {got} vs {want}: {value}");
}

fn assert_summary(value: &Value, want: &pt_stats::changepoint::RunLengthSummary) {
    assert_eq!(value["n"], Value::from(want.n), "{value}");
    assert_eq!(
        value["map_run_length"],
        Value::from(want.map_run_length),
        "{value}"
    );
    assert_close(value, "expected_run_length", want.expected_run_length);
    assert_close(value, "p_run_under_5", want.p_run_under_5);
    assert_close(value, "predictive_vol", want.predictive_vol);
}

#[test]
fn regime_summarises_the_504_returns_of_505_closes() {
    let series = closes(505);
    let want = expected(&series, 250.0);
    let value = answer(UNIVERSE, &view_of(&series));
    assert_eq!(want.n, 504);
    assert!(want.predictive_vol > 0.0 && want.expected_run_length > 0.0);
    assert_summary(&value, &want);
}

#[test]
fn regime_reads_only_the_last_505_closes() {
    let series = closes(600);
    let want = expected(&series[95..], 250.0);
    let value = answer(UNIVERSE, &view_of(&series));
    assert_summary(&value, &want);
}

#[test]
fn bars_after_the_session_change_nothing() {
    let series = closes(505);
    let mut view = view_of(&series);
    let before = run(UNIVERSE, &view, "SPY");
    view.push_adj_close(&sym("SPY"), day("2024-03-04"), 1.0);
    view.push_adj_close(&sym("SPY"), day("2024-03-05"), 900.0);
    assert_eq!(run(UNIVERSE, &view, "SPY"), before);
}

#[test]
fn thirty_closes_give_n_29() {
    let series = closes(30);
    let want = expected(&series, 250.0);
    let value = answer(UNIVERSE, &view_of(&series));
    assert_eq!(value["n"], Value::from(29), "{value}");
    assert_summary(&value, &want);
}

#[test]
fn two_closes_give_one_return() {
    let series = closes(2);
    let value = answer(UNIVERSE, &view_of(&series));
    assert_eq!(value["n"], Value::from(1), "{value}");
    assert_summary(&value, &expected(&series, 250.0));
}

#[test]
fn fewer_than_two_closes_are_the_error_no_bars() {
    assert_eq!(
        run(UNIVERSE, &view_of(&closes(1)), "SPY"),
        "{\"error\":\"no bars\"}"
    );
    assert_eq!(
        run(UNIVERSE, &MemoryView::new(), "SPY"),
        "{\"error\":\"no bars\"}"
    );
    assert_eq!(
        run(UNIVERSE, &view_of(&closes(505)), "AAPL"),
        "{\"error\":\"no bars\"}"
    );
}

#[test]
fn regime_uses_the_configured_bocpd_lambda() {
    let config = format!("{UNIVERSE}\n[tools]\nbocpd_lambda = \"20\"\n");
    let series = closes(505);
    let want = expected(&series, 20.0);
    let default = expected(&series, 250.0);
    assert!((want.expected_run_length - default.expected_run_length).abs() > 1e-6);
    assert_summary(&answer(&config, &view_of(&series)), &want);
}

#[test]
fn regime_uses_the_configured_bocpd_a_and_b() {
    let config = format!("{UNIVERSE}\n[tools]\nbocpd_a = \"3\"\nbocpd_b = \"0.0004\"\n");
    let series = closes(505);
    let want = expected_with(&series, 250.0, 3.0, 0.0004);
    let default = expected(&series, 250.0);
    assert!((want.predictive_vol - default.predictive_vol).abs() > TOL);
    assert!((want.p_run_under_5 - default.p_run_under_5).abs() > TOL);
    let value = answer(&config, &view_of(&series));
    assert_summary(&value, &want);
    let got_vol = value["predictive_vol"].as_f64().expect("a number");
    assert!(
        (got_vol - default.predictive_vol).abs() > TOL,
        "{got_vol} equals the default-parameter answer: {value}"
    );
}
