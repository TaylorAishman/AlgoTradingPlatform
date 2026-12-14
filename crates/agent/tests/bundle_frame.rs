//! R-953: `bundle::build` writes `universe`, `strategies` and `macro` in the order of Arch 6.9
//! and counts the backfilled `macro` rows (D-261, D-133, D-134).

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs, MacroRow, StrategyRow, UniverseRow};

const MAX_BYTES: usize = 1_000_000;
const KNOWN: &str = r#"{"agent_id":"agent-0123456789abcdef","backfilled":0,"created_at":"2024-03-01T22:30:00Z","cut_at":"2024-03-01T21:00:00Z","events":[],"filings":[],"fundamentals":[],"headlines":[],"macro":[],"previous_allocation":null,"prices":{},"session":"2024-03-01","strategies":[],"truncated":0,"universe":[],"version":1}"#;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn base() -> BundleInputs {
    BundleInputs {
        agent_id: "agent-0123456789abcdef".to_string(),
        session: NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
        universe: vec![],
        strategies: vec![],
        previous_allocation: None,
        prices: vec![],
        macro_rows: vec![],
        events: vec![],
        filings: vec![],
        fundamentals: vec![],
        headlines: vec![],
    }
}

fn universe(symbol: &str, kind: &str) -> UniverseRow {
    UniverseRow {
        symbol: symbol.to_string(),
        kind: kind.to_string(),
    }
}

fn strategy(id: &str, allocatable: bool) -> StrategyRow {
    StrategyRow {
        id: id.to_string(),
        allocatable,
    }
}

fn macro_row(series: &str, date: &str, value: &str, available: &str, backfilled: bool) -> MacroRow {
    MacroRow {
        series: series.to_string(),
        date: date.to_string(),
        value: value.to_string(),
        available_at: at(available),
        backfilled,
    }
}

fn filled() -> BundleInputs {
    let mut inputs = base();
    inputs.universe = vec![
        universe("TLT", "etf"),
        universe("SPY", "etf"),
        universe("AAPL", "stock"),
        universe("SPY", "etf"),
        universe("SPY", "a"),
    ];
    inputs.strategies = vec![
        strategy("tsmom-v1", true),
        strategy("bh-volscaled-v1", false),
        strategy("tsmom-v1", false),
    ];
    inputs.macro_rows = vec![
        macro_row("DGS10", "2024-02-29", "4.25", "2024-03-01T20:59:59Z", true),
        macro_row("DGS10", "2024-02-28", "4.27", "2024-03-01T20:59:59Z", false),
        macro_row(
            "CPI",
            "2024-01-31",
            "3.1 \"x\"",
            "2024-03-01T13:30:00.500Z",
            true,
        ),
        macro_row("DGS10", "2024-02-29", "4.20", "2024-03-01T20:00:00Z", false),
    ];
    inputs
}

#[test]
fn backfilled_macro_rows_are_counted_in_the_second_key() {
    let text = build(&filled(), MAX_BYTES);
    assert!(
        text.starts_with(r#"{"agent_id":"agent-0123456789abcdef","backfilled":2,"created_at":"#)
    );
}

#[test]
fn macro_rows_are_ordered_by_series_date_value_with_quotes_escaped() {
    let text = build(&filled(), MAX_BYTES);
    let fragment = r#""macro":[{"available_at":"2024-03-01T13:30:00.500Z","date":"2024-01-31","series":"CPI","value":"3.1 \"x\""},{"available_at":"2024-03-01T20:59:59Z","date":"2024-02-28","series":"DGS10","value":"4.27"},{"available_at":"2024-03-01T20:00:00Z","date":"2024-02-29","series":"DGS10","value":"4.20"},{"available_at":"2024-03-01T20:59:59Z","date":"2024-02-29","series":"DGS10","value":"4.25"}],"previous_allocation":"#;
    assert!(text.contains(fragment), "{text}");
}

#[test]
fn strategies_and_universe_are_sorted_and_duplicates_kept() {
    let text = build(&filled(), MAX_BYTES);
    let tail = r#""strategies":[{"allocatable":false,"id":"bh-volscaled-v1"},{"allocatable":false,"id":"tsmom-v1"},{"allocatable":true,"id":"tsmom-v1"}],"truncated":0,"universe":[{"kind":"stock","symbol":"AAPL"},{"kind":"a","symbol":"SPY"},{"kind":"etf","symbol":"SPY"},{"kind":"etf","symbol":"SPY"},{"kind":"etf","symbol":"TLT"}],"version":1}"#;
    assert!(text.ends_with(tail), "{text}");
}

#[test]
fn reversed_lists_give_equal_bytes() {
    let mut reversed = filled();
    reversed.universe.reverse();
    reversed.strategies.reverse();
    reversed.macro_rows.reverse();
    assert_eq!(build(&reversed, MAX_BYTES), build(&filled(), MAX_BYTES));
}

#[test]
fn empty_lists_give_the_known_text() {
    assert_eq!(build(&base(), MAX_BYTES), KNOWN);
}
