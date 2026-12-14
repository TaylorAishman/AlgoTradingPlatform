//! R-954: `bundle::build` writes `previous_allocation` and `prices` (D-257, D-261, D-133).

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs, PriceRow, UniverseRow};
use pt_agent::proposal::{from_json, to_json};

const MAX_BYTES: usize = 1_000_000;
const ALLOCATION: &str = r#"{"allocation":{"tsmom-v1":"0.6","bh-volscaled-v1":"0"},"cash":"0.4"}"#;
const KNOWN: &str = r#"{"agent_id":"agent-0123456789abcdef","backfilled":0,"created_at":"2024-03-01T22:30:00Z","cut_at":"2024-03-01T21:00:00Z","events":[],"filings":[],"fundamentals":[],"headlines":[],"macro":[],"previous_allocation":{"allocation":{"bh-volscaled-v1":"0","tsmom-v1":"0.6"},"cash":"0.4"},"prices":{"QQQ":[{"close":null,"date":"2024-03-01"}],"SPY":[{"close":1e-7,"date":"2024-02-23"},{"close":-0.0,"date":"2024-02-26"},{"close":0.1,"date":"2024-02-27"},{"close":null,"date":"2024-02-28"},{"close":507.0,"date":"2024-02-29"},{"close":508.0,"date":"2024-02-29"},{"close":510.5,"date":"2024-03-01"}],"TLT":[]},"session":"2024-03-01","strategies":[],"truncated":0,"universe":[{"kind":"etf","symbol":"SPY"},{"kind":"etf","symbol":"TLT"}],"version":1}"#;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn price(symbol: &str, day: u32, month: u32, close: f64) -> PriceRow {
    PriceRow {
        symbol: symbol.to_string(),
        date: NaiveDate::from_ymd_opt(2024, month, day).expect("a date"),
        close,
    }
}

fn etf(symbol: &str) -> UniverseRow {
    UniverseRow {
        symbol: symbol.to_string(),
        kind: "etf".to_string(),
    }
}

fn base() -> BundleInputs {
    BundleInputs {
        agent_id: "agent-0123456789abcdef".to_string(),
        session: NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
        universe: vec![etf("TLT"), etf("SPY")],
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

fn full() -> BundleInputs {
    let mut inputs = base();
    inputs.previous_allocation = Some(from_json(ALLOCATION).expect("an allocation"));
    inputs.prices = vec![
        price("SPY", 1, 3, 510.5),
        price("SPY", 29, 2, 508.0),
        price("QQQ", 1, 3, f64::NAN),
        price("SPY", 28, 2, f64::INFINITY),
        price("SPY", 27, 2, 0.1),
        price("SPY", 26, 2, -0.0),
        price("SPY", 23, 2, 1e-7),
        price("SPY", 29, 2, 507.0),
    ];
    inputs
}

#[test]
fn prices_and_previous_allocation_give_the_known_bytes() {
    assert_eq!(build(&full(), MAX_BYTES), KNOWN);
}

#[test]
fn previous_allocation_is_the_to_json_object_before_prices() {
    let inputs = full();
    let a = inputs.previous_allocation.clone().expect("some");
    let expected = format!("\"previous_allocation\":{},\"prices\":", to_json(&a));
    assert!(build(&inputs, MAX_BYTES).contains(&expected));
}

#[test]
fn reversed_price_list_gives_equal_bytes() {
    let mut inputs = full();
    inputs.prices.reverse();
    assert_eq!(build(&inputs, MAX_BYTES), KNOWN);
}

#[test]
fn no_allocation_and_no_price_row_give_null_and_empty_lists() {
    let text = build(&base(), MAX_BYTES);
    assert!(text.contains(r#""previous_allocation":null,"prices":{"SPY":[],"TLT":[]},"session":"#));
}
