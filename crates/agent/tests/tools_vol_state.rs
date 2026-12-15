//! R-758: `execute` answers `vol_state` with the four quantities of Arch 6.8 (D-141, D-185,
//! S122-F02, S122-C19, S139-F02, S82-F24, S82-F05; research-volatility card; Arch 6.6
//! "The market view" and 6.8).

use std::collections::BTreeSet;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::{HistoryView, MemoryView};
use pt_store::db::Store;
use pt_strategy::estimate::{estimate_risk, VolParams};
use serde_json::Value;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[strategy]\nvol_min_obs = 10\n\n[agent]\ntools = [\"tsmom-v1\"]\n";

/// R-758 states the monthly figures to 1e-9.
const TOL: f64 = 1e-9;
/// The ewma is compared with the same function run on the same closes.
const EWMA_TOL: f64 = 1e-12;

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
        &ToolCall::VolState {
            symbol: sym(symbol),
        },
        &env,
    )
}

/// SPY closes on `n` consecutive days from `first`; day `i` moves by `step(i)` from the day before.
fn series(first: &str, n: i64, start: f64, step: impl Fn(i64) -> f64) -> Vec<(NaiveDate, f64)> {
    (0..n)
        .scan(start, |close, i| {
            if i > 0 {
                *close *= 1.0 + step(i);
            }
            Some((day(first) + Duration::days(i), *close))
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

fn number(answer: &Value, key: &str) -> f64 {
    answer[key].as_f64().expect("a number")
}

/// 23 closes on 2024-02-01 to 2024-02-23: 22 returns, alternating +1% and -1%, all in February;
/// then one close on the session, 2024-03-01, whose return belongs to March.
fn alternating() -> Vec<(NaiveDate, f64)> {
    let mut closes = series("2024-02-01", 23, 100.0, |i| {
        if i % 2 == 1 {
            0.01
        } else {
            -0.01
        }
    });
    closes.push((day("2024-03-01"), 150.0));
    closes
}

#[test]
fn vol_state_gives_the_four_keys_and_the_stated_monthly_figures() {
    let closes = alternating();
    let answer = run(UNIVERSE, &view_of(&closes), "SPY");
    let value: Value = serde_json::from_str(&answer).expect("the answer is JSON");
    let keys: Vec<&str> = value
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        vec!["ewma", "rv_month", "scale_inverse_variance", "scale_target"],
        "{answer}"
    );
    // The March close and its return are outside the last complete month.
    assert!(
        (number(&value, "rv_month") - 0.1624807681).abs() <= TOL,
        "{answer}"
    );
    assert!(
        (number(&value, "scale_inverse_variance") - 37.8787878788).abs() <= TOL,
        "{answer}"
    );
}

#[test]
fn ewma_is_the_estimate_risk_volatility_and_scale_target_is_target_vol_over_it() {
    let closes = alternating();
    let view = view_of(&closes);
    let params = VolParams {
        com_days: 60.0,
        annualization: 261.0,
        min_obs: 10,
        max_obs: 504,
    };
    let spy = sym("SPY");
    let risk = estimate_risk(
        std::slice::from_ref(&spy),
        day("2024-03-01"),
        &view,
        &params,
    );
    let expected = *risk.vols.get(&spy).expect("SPY is eligible");
    let value: Value = serde_json::from_str(&run(UNIVERSE, &view, "SPY")).expect("JSON");
    assert!(expected > 0.0);
    assert!(
        (number(&value, "ewma") - expected).abs() <= EWMA_TOL,
        "{value}"
    );
    // sizing.target_vol defaults to 0.10.
    let target = number(&value, "scale_target");
    assert!(
        (target - 0.10 / expected).abs() <= EWMA_TOL * target,
        "{value}"
    );
}

#[test]
fn scale_target_follows_the_configured_target_vol() {
    let config = format!("{UNIVERSE}\n[sizing]\ntarget_vol = \"0.2\"\n");
    let closes = alternating();
    let view = view_of(&closes);
    let value: Value = serde_json::from_str(&run(&config, &view, "SPY")).expect("JSON");
    let target = number(&value, "scale_target");
    let ewma = number(&value, "ewma");
    assert!((target - 0.2 / ewma).abs() <= EWMA_TOL * target, "{value}");
}

#[test]
fn a_symbol_without_bars_is_the_error_no_bars() {
    let closes = alternating();
    assert_eq!(
        run(UNIVERSE, &view_of(&closes), "AAPL"),
        "{\"error\":\"no bars\"}"
    );
    assert_eq!(
        run(UNIVERSE, &MemoryView::new(), "SPY"),
        "{\"error\":\"no bars\"}"
    );
}

#[test]
fn a_month_with_no_return_gives_null_monthly_figures() {
    // 30 closes in January only: nothing in February.
    let closes = series("2024-01-01", 30, 100.0, |i| {
        if i % 2 == 1 {
            0.01
        } else {
            -0.01
        }
    });
    let value: Value =
        serde_json::from_str(&run(UNIVERSE, &view_of(&closes), "SPY")).expect("JSON");
    assert_eq!(value["rv_month"], Value::Null, "{value}");
    assert_eq!(value["scale_inverse_variance"], Value::Null, "{value}");
    assert!(value["ewma"].as_f64().expect("a number") > 0.0, "{value}");
}

#[test]
fn a_month_with_one_return_gives_null_monthly_figures() {
    // January closes, then one close on February 29: one return in February.
    let mut closes = series("2024-01-01", 30, 100.0, |i| {
        if i % 2 == 1 {
            0.01
        } else {
            -0.01
        }
    });
    closes.push((day("2024-02-29"), 101.0));
    let value: Value =
        serde_json::from_str(&run(UNIVERSE, &view_of(&closes), "SPY")).expect("JSON");
    assert_eq!(value["rv_month"], Value::Null, "{value}");
    assert_eq!(value["scale_inverse_variance"], Value::Null, "{value}");
    assert!(number(&value, "ewma") > 0.0, "{value}");
}

#[test]
fn a_month_with_three_returns_gives_a_monthly_figure() {
    let mut closes = series("2024-01-01", 30, 100.0, |i| {
        if i % 2 == 1 {
            0.01
        } else {
            -0.01
        }
    });
    closes.extend(series("2024-02-10", 4, 100.0, |i| {
        if i % 2 == 1 {
            0.01
        } else {
            -0.01
        }
    }));
    let value: Value =
        serde_json::from_str(&run(UNIVERSE, &view_of(&closes), "SPY")).expect("JSON");
    // February holds the three steps of the second series and the step from the January 30
    // close to the February 10 close: J = 4, r0 = 1 / (1.01^15 * 0.99^14) - 1, and
    // rv_month = sqrt(12 * (22 / 4) * (r0^2 + 3 * 0.01^2)).
    assert!(
        (number(&value, "rv_month") - 0.1567928854).abs() <= TOL,
        "{value}"
    );
    assert!(
        (number(&value, "scale_inverse_variance") - 40.6768482776).abs() <= TOL,
        "{value}"
    );
}
