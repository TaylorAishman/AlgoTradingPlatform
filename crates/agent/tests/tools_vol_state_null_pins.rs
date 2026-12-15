//! R-1025: `vol_state` writes `null` for each figure it cannot form and keeps its four keys.
//! R-1026: its `ewma` is the `estimate_risk` volatility under the `VolParams` that
//! `tool_context` maps from `[strategy]` (D-338, D-141, D-140; research-volatility card;
//! Arch 6.6 "Tool results, exact").

use std::collections::BTreeSet;
use std::sync::Arc;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::context::tool_context;
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_calendar::calendar::TradingCalendar;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_store::db::Store;
use pt_strategy::estimate::{estimate_risk, VolParams};
use serde_json::Value;

/// The base config of the tool fixture; a case appends its tables.
const BASE: &str = "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n\n";

/// R-1025 and R-1026 state each figure to 10 decimals, so 1e-9 (the tool fixture).
const TOL: f64 = 1e-9;
/// R-1025 (2) and R-1026 (2): equality with `estimate_risk` of the same inputs.
const SAME_TOL: f64 = 1e-12;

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

fn config(tables: &str) -> Config {
    parse(&format!("{BASE}{tables}")).expect("the config parses")
}

fn min_obs_10() -> Config {
    config("[strategy]\nvol_min_obs = 10\n")
}

/// Closes on `n` consecutive days from `first`; day `i` is the close of day `i - 1` times
/// `1 + step(i)`.
fn closes(first: &str, n: i64, step: impl Fn(i64) -> f64) -> Vec<(NaiveDate, f64)> {
    (0..n)
        .scan(100.0, |close, i| {
            if i > 0 {
                *close *= 1.0 + step(i);
            }
            Some((day(first) + Duration::days(i), *close))
        })
        .collect()
}

fn alternating(x: f64) -> impl Fn(i64) -> f64 {
    move |i| if i % 2 == 1 { x } else { -x }
}

fn view_of(closes: &[(NaiveDate, f64)]) -> MemoryView {
    let mut view = MemoryView::new();
    closes
        .iter()
        .for_each(|(date, close)| view.push_adj_close(&spy(), *date, *close));
    view
}

fn run(cfg: &Config, view: &MemoryView) -> String {
    let store = Store::open_in_memory().expect("a store");
    let allocatable = BTreeSet::new();
    let env = ToolEnv {
        store: &store,
        cfg,
        view,
        allocatable: &allocatable,
        session: day("2024-03-01"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    execute(&ToolCall::VolState { symbol: spy() }, &env)
}

fn parsed(answer: &str) -> Value {
    serde_json::from_str(answer).expect("the answer is JSON")
}

fn number(value: &Value, key: &str) -> f64 {
    value[key].as_f64().expect("a number")
}

fn assert_near(actual: f64, expected: f64, tol: f64, what: &str) {
    assert!(
        (actual - expected).abs() <= tol,
        "{what}: {actual} vs {expected}"
    );
}

fn estimated(view: &MemoryView, params: &VolParams) -> f64 {
    let risk = estimate_risk(&[spy()], day("2024-03-01"), view, params);
    *risk.vols.get(&spy()).expect("SPY is eligible")
}

#[test]
fn too_few_returns_give_null_ewma_and_scale_target_in_byte_order() {
    // R-1025 (1)
    let answer = run(
        &min_obs_10(),
        &view_of(&closes("2024-02-10", 5, alternating(0.01))),
    );
    let value = parsed(&answer);
    let positions: Vec<usize> = ["ewma", "rv_month", "scale_inverse_variance", "scale_target"]
        .iter()
        .map(|key| {
            answer
                .find(&format!("\"{key}\":"))
                .unwrap_or_else(|| panic!("{key} in {answer}"))
        })
        .collect();
    assert!(positions.windows(2).all(|w| w[0] < w[1]), "{answer}");
    assert_eq!(value.as_object().expect("an object").len(), 4, "{answer}");
    assert_eq!(value["ewma"], Value::Null, "{answer}");
    assert_eq!(value["scale_target"], Value::Null, "{answer}");
    assert_near(number(&value, "rv_month"), 0.1624807681, TOL, "rv_month");
    assert_near(
        number(&value, "scale_inverse_variance"),
        37.8787878788,
        TOL,
        "scale_inverse_variance",
    );
}

#[test]
fn a_month_of_zero_returns_gives_rv_month_zero_and_null_scale_inverse_variance() {
    // R-1025 (2)
    let mut series = closes("2024-01-01", 31, alternating(0.01));
    let last = series[30].1;
    series.extend((0..29).map(|d| (day("2024-02-01") + Duration::days(d), last)));
    let view = view_of(&series);
    let answer = run(&min_obs_10(), &view);
    let value = parsed(&answer);
    assert!(answer.contains("\"rv_month\":0.0,"), "{answer}");
    let object = value.as_object().expect("an object");
    assert_eq!(object.len(), 4, "{answer}");
    assert!(object.contains_key("scale_inverse_variance"), "{answer}");
    assert_eq!(object["scale_inverse_variance"], Value::Null, "{answer}");
    let params = VolParams {
        com_days: 60.0,
        annualization: 261.0,
        min_obs: 10,
        max_obs: 504,
    };
    let ewma = number(&value, "ewma");
    assert_near(ewma, estimated(&view, &params), SAME_TOL, "ewma");
    assert_near(ewma, 0.1007132788, TOL, "ewma literal");
    assert_near(
        number(&value, "scale_target"),
        0.9929177286,
        TOL,
        "scale_target",
    );
}

#[test]
fn every_close_equal_gives_the_exact_answer_with_three_nulls() {
    // R-1025 (3): a volatility of zero is ineligible.
    let answer = run(&min_obs_10(), &view_of(&closes("2024-01-01", 60, |_| 0.0)));
    assert_eq!(
        answer,
        "{\"ewma\":null,\"rv_month\":0.0,\"scale_inverse_variance\":null,\"scale_target\":null}"
    );
}

#[test]
fn a_return_that_is_not_finite_gives_null_figures_and_no_error_key() {
    // R-1025 (4): the close of 2024-02-15 is 0.0; scale_inverse_variance is not asserted.
    let series: Vec<(NaiveDate, f64)> = closes("2024-01-01", 60, alternating(0.01))
        .into_iter()
        .map(|(date, close)| {
            (
                date,
                if date == day("2024-02-15") {
                    0.0
                } else {
                    close
                },
            )
        })
        .collect();
    let answer = run(&min_obs_10(), &view_of(&series));
    let value = parsed(&answer);
    let object = value.as_object().expect("an object");
    let mut keys: Vec<&str> = object.keys().map(|k| k.as_str()).collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        ["ewma", "rv_month", "scale_inverse_variance", "scale_target"],
        "{answer}"
    );
    assert!(!object.contains_key("error"), "{answer}");
    for key in ["ewma", "rv_month", "scale_target"] {
        assert!(object.contains_key(key), "{key} in {answer}");
        assert_eq!(object[key], Value::Null, "{key} in {answer}");
    }
}

const CONFIGURED: &str = "[strategy]\nvol_com_days = 20\nvol_annualization = 252\n\
vol_min_obs = 5\nvol_max_obs = 15\n\n[sizing]\ntarget_vol = 0.2\n";

fn configured_view() -> MemoryView {
    view_of(&closes("2024-01-01", 61, |i| {
        if i < 40 {
            alternating(0.01)(i)
        } else {
            alternating(0.03)(i)
        }
    }))
}

fn configured_params() -> VolParams {
    VolParams {
        com_days: 20.0,
        annualization: 252.0,
        min_obs: 5,
        max_obs: 15,
    }
}

#[test]
fn tool_context_maps_the_four_vol_settings() {
    // R-1026 (1)
    let calendar = Arc::new(TradingCalendar::new(vec![day("2024-03-01")]).expect("ascending"));
    let ctx = tool_context(&config(CONFIGURED), calendar).expect("a context");
    let want = configured_params();
    assert_near(ctx.vol.com_days, want.com_days, SAME_TOL, "com_days");
    assert_near(
        ctx.vol.annualization,
        want.annualization,
        SAME_TOL,
        "annualization",
    );
    assert_eq!(ctx.vol.min_obs, want.min_obs);
    assert_eq!(ctx.vol.max_obs, want.max_obs);
}

#[test]
fn ewma_and_scale_target_follow_the_configured_vol_values() {
    // R-1026 (2), (3)
    let view = configured_view();
    let value = parsed(&run(&config(CONFIGURED), &view));
    let ewma = number(&value, "ewma");
    assert_near(
        ewma,
        estimated(&view, &configured_params()),
        SAME_TOL,
        "ewma",
    );
    assert_near(ewma, 0.4750802817, TOL, "ewma literal");
    assert_near(
        number(&value, "scale_target"),
        0.4209814798,
        TOL,
        "scale_target",
    );
}

#[test]
fn the_default_vol_settings_give_another_ewma_on_the_same_view() {
    // R-1026 (4): the config of R-1025.
    let value = parsed(&run(&min_obs_10(), &configured_view()));
    assert_near(number(&value, "ewma"), 0.3512396069, TOL, "ewma");
}
