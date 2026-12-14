//! R-870 (Arch 8.3): `bundle::build` from 500 records and 40 symbols takes under 1 s in the
//! release profile (D-156, D-188). The timing test is T3 and runs only under `--ignored`.

use std::time::{Duration, Instant};

use chrono::{DateTime, Duration as Span, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs, HeadlineRow, PriceRow, UniverseRow};
use serde_json::Value;

const MAX_BYTES: usize = 1_000_000;
const SYMBOLS: i64 = 40;
const HEADLINES: i64 = 500;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn symbol(index: i64) -> String {
    format!("SYM{index:02}")
}

/// 500 headlines of 100 characters spread over 40 symbols, one minute apart, with 40 universe
/// rows and one price row per symbol.
fn inputs() -> BundleInputs {
    let first = at("2024-03-01T08:00:00Z");
    BundleInputs {
        agent_id: "agent-0123456789abcdef".to_string(),
        session: NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date"),
        cut_at: at("2024-03-01T21:00:00Z"),
        created_at: at("2024-03-01T22:30:00Z"),
        universe: (0..SYMBOLS)
            .map(|index| UniverseRow {
                symbol: symbol(index),
                kind: "stock".to_string(),
            })
            .collect(),
        strategies: vec![],
        previous_allocation: None,
        prices: (0..SYMBOLS)
            .map(|index| PriceRow {
                symbol: symbol(index),
                date: NaiveDate::from_ymd_opt(2024, 2, 29).expect("a date"),
                close: 100.0 + index as f64,
            })
            .collect(),
        macro_rows: vec![],
        events: vec![],
        filings: vec![],
        fundamentals: vec![],
        headlines: (0..HEADLINES)
            .map(|index| HeadlineRow {
                id: index,
                symbol: symbol(index % SYMBOLS),
                available_at: first + Span::minutes(index),
                text: format!("{index:03}{}", "x".repeat(97)),
                stale: None,
                sestm: None,
                backfilled: false,
            })
            .collect(),
    }
}

// R-870: one `build` call over 500 headlines of 40 symbols, untimed seeding, under 1 s, and
// the text keeps every headline (the limit of 1,000,000 bytes cuts none).
#[test]
#[ignore = "T3: wall clock"]
fn build_of_500_records_and_40_symbols_takes_under_one_second() {
    let bundle_inputs = inputs();
    let started = Instant::now();
    let text = build(&bundle_inputs, MAX_BYTES);
    let elapsed = started.elapsed();
    let parsed: Value = serde_json::from_str(&text).expect("the bundle is JSON");
    assert_eq!(
        parsed["headlines"]
            .as_array()
            .expect("headlines is an array")
            .len(),
        500
    );
    assert!(
        elapsed < Duration::from_secs(1),
        "build took {elapsed:?}, the bound is 1 s"
    );
}
