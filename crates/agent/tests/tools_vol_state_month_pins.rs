//! R-1024: `execute` forms the `rv_month` of `vol_state` over the calendar month before the
//! month of the session, counting a return in the month of its own date (D-338, D-141,
//! S82-F05, S82-F24; research-volatility card; Arch 6.6 "Tool results, exact").

use std::collections::BTreeSet;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_store::db::Store;
use serde_json::Value;

/// The base config of the tool fixture with `vol_min_obs = 10`.
const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[strategy]\nvol_min_obs = 10\n\n[agent]\ntools = [\"tsmom-v1\"]\n";

/// R-1024 states the figures to 1e-9 (the tool fixture).
const TOL: f64 = 1e-9;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn spy() -> Symbol {
    Symbol::new("SPY").expect("a symbol")
}

/// Runs `VolState { SPY }` at `session` and returns the answer text.
fn run(closes: &[(NaiveDate, f64)], session: &str) -> String {
    let cfg: Config = parse(CONFIG).expect("the config parses");
    let store = Store::open_in_memory().expect("a store");
    let allocatable = BTreeSet::new();
    let mut view = MemoryView::new();
    closes
        .iter()
        .for_each(|(date, close)| view.push_adj_close(&spy(), *date, *close));
    let env = ToolEnv {
        store: &store,
        cfg: &cfg,
        view: &view,
        allocatable: &allocatable,
        session: day(session),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    execute(&ToolCall::VolState { symbol: spy() }, &env)
}

fn fixed(pairs: &[(&str, f64)]) -> Vec<(NaiveDate, f64)> {
    pairs.iter().map(|(d, c)| (day(d), *c)).collect()
}

/// "The two-month view": 31 closes of January alternating 0.01, then one close per day of
/// February, times 1.02 on an odd day of the month and 0.98 on an even one.
fn two_month() -> Vec<(NaiveDate, f64)> {
    let start = day("2024-01-01");
    let january: Vec<(NaiveDate, f64)> = (0..31)
        .scan(100.0, |close, i| {
            if i > 0 {
                *close *= if i % 2 == 1 { 1.01 } else { 0.99 };
            }
            Some((start + Duration::days(i), *close))
        })
        .collect();
    let last = january[30].1;
    let february = (1..=29).scan(last, |close, d| {
        *close *= if d % 2 == 1 { 1.02 } else { 0.98 };
        Some((day("2024-02-01") + Duration::days(d - 1), *close))
    });
    january.iter().copied().chain(february).collect()
}

fn figure(value: &Value, key: &str) -> f64 {
    value[key].as_f64().expect("a number")
}

fn assert_months(answer: &str, rv: f64, siv: f64) {
    let value: Value = serde_json::from_str(answer).expect("the answer is JSON");
    assert!((figure(&value, "rv_month") - rv).abs() <= TOL, "{answer}");
    assert!(
        (figure(&value, "scale_inverse_variance") - siv).abs() <= TOL,
        "{answer}"
    );
}

/// Asserts that the answer holds the four keys of `vol_state` and that each key of `nulls`
/// is present with the value `null`.
fn assert_null_keys(answer: &str, nulls: &[&str]) {
    let value: Value = serde_json::from_str(answer).expect("the answer is JSON");
    let object = value.as_object().expect("an object");
    let keys: Vec<&str> = object.keys().map(|k| k.as_str()).collect();
    assert_eq!(
        keys,
        ["ewma", "rv_month", "scale_inverse_variance", "scale_target"],
        "{answer}"
    );
    for key in nulls {
        assert_eq!(object[*key], Value::Null, "{key} in {answer}");
    }
}

fn assert_null_months(answer: &str) {
    assert_null_keys(
        answer,
        &["ewma", "rv_month", "scale_inverse_variance", "scale_target"],
    );
}

#[test]
fn a_session_in_march_uses_the_29_returns_of_february() {
    // R-1024 (1)
    assert_months(&run(&two_month(), "2024-03-01"), 0.3249615362, 9.4696969697);
}

#[test]
fn the_last_day_of_february_still_uses_the_returns_of_january() {
    // R-1024 (2): the month before the month of the session, not the month just ended.
    assert_months(
        &run(&two_month(), "2024-02-29"),
        0.1624807681,
        37.8787878788,
    );
}

#[test]
fn a_session_in_the_middle_of_february_uses_the_returns_of_january() {
    // R-1024 (3)
    assert_months(
        &run(&two_month(), "2024-02-15"),
        0.1624807681,
        37.8787878788,
    );
}

#[test]
fn two_returns_give_a_figure_and_the_first_return_uses_the_close_of_january() {
    // R-1024 (4): J = 2; the return of 2024-02-01 is formed with the 2024-01-31 close.
    let closes = fixed(&[
        ("2024-01-31", 100.0),
        ("2024-02-01", 101.0),
        ("2024-02-02", 100.0),
    ]);
    let answer = run(&closes, "2024-03-01");
    assert_months(&answer, 0.1616784087, 38.2556819119);
    assert_null_keys(&answer, &["ewma", "scale_target"]);
}

#[test]
fn one_return_in_the_month_gives_null_figures() {
    // R-1024 (5): J = 1.
    let closes = fixed(&[("2024-01-31", 100.0), ("2024-02-01", 101.0)]);
    assert_null_months(&run(&closes, "2024-03-01"));
}

#[test]
fn the_first_close_of_a_month_without_an_earlier_close_forms_no_return() {
    // R-1024 (6): only one return (2024-02-02) is formed.
    let closes = fixed(&[("2024-02-01", 100.0), ("2024-02-02", 101.0)]);
    assert_null_months(&run(&closes, "2024-03-01"));
}

#[test]
fn a_session_in_january_uses_december_of_the_year_before() {
    // R-1024 (7)
    let closes = fixed(&[
        ("2023-11-30", 100.0),
        ("2023-12-01", 101.0),
        ("2023-12-04", 100.0),
    ]);
    let answer = run(&closes, "2024-01-02");
    assert_months(&answer, 0.1616784087, 38.2556819119);
    assert_null_keys(&answer, &["ewma", "scale_target"]);
}

#[test]
fn a_view_with_no_close_on_or_before_the_session_is_no_bars() {
    // R-1024 (8)
    let closes = fixed(&[("2024-03-04", 100.0)]);
    assert_eq!(
        run(&closes, "2024-03-01"),
        "{\"error\":\"no bars\"}",
        "the only close is after the session"
    );
}
