//! R-1020: `execute` answers `features` with one row per stored period, the latest, and at most
//! the latest 252 rows (D-335, S157-X09, S157-X10; Revision 21 Q-R43).

use std::collections::BTreeSet;

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::tools::{execute, ToolEnv};
use pt_agent::toolspec::ToolCall;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;
use pt_core::view::{FeatureName, MemoryView};
use pt_store::db::Store;
use pt_store::pit::NewFeature;
use serde_json::Value;

const CONFIG: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"320193\"\nsic = 3571\n\n\
[agent]\ntools = [\"tsmom-v1\"]\n";

/// Values of these tests are binary fractions or small integers; R-1020 compares within 1e-12.
const TOL: f64 = 1e-12;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

/// A stored row: (period, value, available_at, computed_at).
type Stored = (String, f64, DateTime<Utc>, DateTime<Utc>);

fn stored(period: &str, value: f64, available: &str, computed: &str) -> Stored {
    (period.to_string(), value, at(available), at(computed))
}

/// Writes the rows in the order given and answers the `features` call for AAPL, `gpa`.
fn answer_of(rows: &[Stored]) -> Vec<(String, String, f64)> {
    let hashes: Vec<String> = (0..rows.len()).map(|i| format!("sha-{i}")).collect();
    let new: Vec<NewFeature> = rows
        .iter()
        .zip(&hashes)
        .map(|(row, hash)| NewFeature {
            entity: "AAPL",
            name: "gpa",
            version: 1,
            period: &row.0,
            value: row.1,
            available_at: row.2,
            computed_at: row.3,
            inputs_sha256: hash,
        })
        .collect();
    let store = Store::open_in_memory().expect("a store");
    store.put_features(&new).expect("features stored");
    let cfg: Config = parse(CONFIG).expect("the config parses");
    let allocatable = BTreeSet::new();
    let view = MemoryView::new();
    let env = ToolEnv {
        store: &store,
        cfg: &cfg,
        view: &view,
        allocatable: &allocatable,
        session: "2024-03-01".parse::<NaiveDate>().expect("a date"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
    };
    let call = ToolCall::Features {
        symbol: Symbol::new("AAPL").expect("a symbol"),
        name: FeatureName::new("gpa").expect("a name"),
    };
    let text = execute(&call, &env);
    let value: Value = serde_json::from_str(&text).expect("the answer is JSON");
    value
        .as_array()
        .expect("an array")
        .iter()
        .map(|row| {
            (
                row["available_at"].as_str().expect("text").to_string(),
                row["period"].as_str().expect("text").to_string(),
                row["value"].as_f64().expect("a number"),
            )
        })
        .collect()
}

fn assert_rows(got: &[(String, String, f64)], want: &[(&str, &str, f64)]) {
    assert_eq!(
        got.iter()
            .map(|r| (r.0.as_str(), r.1.as_str()))
            .collect::<Vec<_>>(),
        want.iter().map(|w| (w.0, w.1)).collect::<Vec<_>>()
    );
    let off: Vec<&str> = got
        .iter()
        .zip(want)
        .filter(|(g, w)| (g.2 - w.2).abs() > TOL)
        .map(|(_, w)| w.1)
        .collect();
    assert!(off.is_empty(), "values differ for periods {off:?}");
}

fn instant_text(t: DateTime<Utc>) -> String {
    t.format("%Y-%m-%dT%H:%M:%SZ").to_string()
}

/// The row of `p<i>`: value i, available and computed at 2023-01-01 plus i days.
fn day_row(i: i64) -> Stored {
    let t = at("2023-01-01T00:00:00Z") + Duration::days(i);
    (format!("p{i:03}"), i as f64, t, t)
}

fn expected_days(range: std::ops::RangeInclusive<i64>) -> Vec<(String, String, f64)> {
    range
        .map(|i| {
            let t = at("2023-01-01T00:00:00Z") + Duration::days(i);
            (instant_text(t), format!("p{i:03}"), i as f64)
        })
        .collect()
}

fn assert_days(got: &[(String, String, f64)], want: &[(String, String, f64)]) {
    let want_ref: Vec<(&str, &str, f64)> = want
        .iter()
        .map(|w| (w.0.as_str(), w.1.as_str(), w.2))
        .collect();
    assert_rows(got, &want_ref);
}

#[test]
fn two_rows_of_one_period_give_the_later() {
    let got = answer_of(&[
        stored("2023", 3.25, "2024-02-20T14:00:00Z", "2024-02-20T14:05:00Z"),
        stored("2023", 3.75, "2024-02-28T10:00:00Z", "2024-02-28T10:05:00Z"),
    ]);
    assert_rows(&got, &[("2024-02-28T10:00:00Z", "2023", 3.75)]);
}

#[test]
fn one_available_at_gives_the_row_of_the_greater_id() {
    let got = answer_of(&[
        stored("2023", 1.5, "2024-02-20T14:00:00Z", "2024-02-20T14:05:00Z"),
        stored("2023", 2.5, "2024-02-20T14:00:00Z", "2024-02-20T14:06:00Z"),
    ]);
    assert_rows(&got, &[("2024-02-20T14:00:00Z", "2023", 2.5)]);
}

#[test]
fn a_later_row_the_bundle_may_not_see_hides_nothing() {
    let got = answer_of(&[
        stored("2023", 3.25, "2024-02-20T14:00:00Z", "2024-02-20T14:05:00Z"),
        stored("2023", 9.0, "2024-03-01T21:00:00Z", "2024-03-01T21:05:00Z"),
        stored("2023", 8.0, "2024-02-29T10:00:00Z", "2024-03-01T23:00:00Z"),
    ]);
    assert_rows(&got, &[("2024-02-20T14:00:00Z", "2023", 3.25)]);
}

#[test]
fn the_order_is_that_of_the_kept_rows() {
    let got = answer_of(&[
        stored("A", 1.0, "2024-02-01T10:00:00Z", "2024-02-01T10:00:00Z"),
        stored("B", 2.0, "2024-02-02T10:00:00Z", "2024-02-02T10:00:00Z"),
        stored("A", 3.0, "2024-02-03T10:00:00Z", "2024-02-03T10:00:00Z"),
    ]);
    assert_rows(
        &got,
        &[
            ("2024-02-02T10:00:00Z", "B", 2.0),
            ("2024-02-03T10:00:00Z", "A", 3.0),
        ],
    );
}

#[test]
fn of_253_periods_the_latest_252_are_kept() {
    let rows: Vec<Stored> = (0..=252).map(day_row).collect();
    let got = answer_of(&rows);
    assert_eq!(got.len(), 252);
    assert_days(&got, &expected_days(1..=252));
}

#[test]
fn exactly_252_periods_are_all_kept() {
    let rows: Vec<Stored> = (1..=252).map(day_row).collect();
    let got = answer_of(&rows);
    assert_eq!(got.len(), 252);
    assert_days(&got, &expected_days(1..=252));
}

#[test]
fn the_bound_counts_periods_and_not_stored_rows() {
    let rows: Vec<Stored> = (1..=252)
        .map(day_row)
        .chain(std::iter::once({
            let t = at("2023-01-01T00:00:00Z") + Duration::days(253);
            ("p252".to_string(), 999.0, t, t)
        }))
        .collect();
    let got = answer_of(&rows);
    assert_eq!(got.len(), 252);
    let mut want = expected_days(1..=251);
    want.push((
        instant_text(at("2023-01-01T00:00:00Z") + Duration::days(253)),
        "p252".to_string(),
        999.0,
    ));
    assert_days(&got, &want);
}

#[test]
fn two_stored_periods_that_clean_to_one_text_give_two_rows() {
    let got = answer_of(&[
        stored("2023", 1.0, "2024-02-01T10:00:00Z", "2024-02-01T10:00:00Z"),
        stored(
            "2023\u{7}",
            2.0,
            "2024-02-02T10:00:00Z",
            "2024-02-02T10:00:00Z",
        ),
    ]);
    assert_rows(
        &got,
        &[
            ("2024-02-01T10:00:00Z", "2023", 1.0),
            ("2024-02-02T10:00:00Z", "2023", 2.0),
        ],
    );
}
