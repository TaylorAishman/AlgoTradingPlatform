//! R-955: `bundle::build` writes `events`, `filings` and `fundamentals` (D-257, D-261, D-134).

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs, EventRow, FilingRow, FundamentalRow};

const MAX_BYTES: usize = 1_000_000;
const EMPTY: &str = r#"{"agent_id":"agent-0123456789abcdef","backfilled":0,"created_at":"2024-03-01T22:30:00Z","cut_at":"2024-03-01T21:00:00Z","events":[],"filings":[],"fundamentals":[],"headlines":[],"macro":[],"previous_allocation":null,"prices":{},"session":"2024-03-01","strategies":[],"truncated":0,"universe":[],"version":1}"#;
const KNOWN: &str = r#"{"agent_id":"agent-0123456789abcdef","backfilled":3,"created_at":"2024-03-01T22:30:00Z","cut_at":"2024-03-01T21:00:00Z","events":[{"name":"CPI","scheduled_at":"2024-03-12T12:30:00Z"},{"name":"Auction","scheduled_at":"2024-03-20T18:00:00Z"},{"name":"FOMC","scheduled_at":"2024-03-20T18:00:00Z"}],"filings":[{"available_at":"2024-03-01T11:00:00Z","form":"10-K","period_end":"2023-12-31","sim_cosine":null,"symbol":"JPM"},{"available_at":"2024-03-01T12:00:00Z","form":"10-Q","period_end":"2023-12-30","sim_cosine":null,"symbol":"AAPL"},{"available_at":"2024-03-01T12:00:00Z","form":"10-Q","period_end":"2023-12-31","sim_cosine":0.75,"symbol":"MSFT"}],"fundamentals":[{"gpa":0.25,"period_end":"2023-09-30","symbol":"AAPL"},{"gpa":null,"period_end":"2023-06-30","symbol":"MSFT"}],"headlines":[],"macro":[],"previous_allocation":null,"prices":{},"session":"2024-03-01","strategies":[],"truncated":0,"universe":[],"version":1}"#;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn event(name: &str, scheduled_at: &str, backfilled: bool) -> EventRow {
    EventRow {
        name: name.to_string(),
        scheduled_at: at(scheduled_at),
        backfilled,
    }
}

fn filing(
    symbol: &str,
    period_end: &str,
    available_at: &str,
    sim_cosine: Option<f64>,
    backfilled: bool,
) -> FilingRow {
    FilingRow {
        symbol: symbol.to_string(),
        form: if symbol == "JPM" { "10-K" } else { "10-Q" }.to_string(),
        period_end: period_end.to_string(),
        available_at: at(available_at),
        sim_cosine,
        backfilled,
    }
}

fn fundamental(symbol: &str, gpa: f64, period_end: &str) -> FundamentalRow {
    FundamentalRow {
        symbol: symbol.to_string(),
        gpa,
        period_end: period_end.to_string(),
    }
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

fn full() -> BundleInputs {
    BundleInputs {
        events: vec![
            event("FOMC", "2024-03-20T18:00:00Z", false),
            event("CPI", "2024-03-12T12:30:00Z", true),
            event("Auction", "2024-03-20T18:00:00Z", true),
        ],
        filings: vec![
            filing(
                "MSFT",
                "2023-12-31",
                "2024-03-01T12:00:00Z",
                Some(0.75),
                false,
            ),
            filing(
                "AAPL",
                "2023-12-30",
                "2024-03-01T12:00:00Z",
                Some(f64::NAN),
                false,
            ),
            filing("JPM", "2023-12-31", "2024-03-01T11:00:00Z", None, true),
        ],
        fundamentals: vec![
            fundamental("MSFT", f64::INFINITY, "2023-06-30"),
            fundamental("AAPL", 0.25, "2023-09-30"),
        ],
        ..base()
    }
}

#[test]
fn records_are_ordered_nulled_and_counted_as_backfilled() {
    // R-955 (1): order by instant then name or symbol, NaN and infinity as null, 3 backfilled.
    assert_eq!(build(&full(), MAX_BYTES), KNOWN);
}

#[test]
fn reversed_lists_give_equal_bytes() {
    // R-955 (2)
    let mut reversed = full();
    reversed.events.reverse();
    reversed.filings.reverse();
    reversed.fundamentals.reverse();
    assert_eq!(build(&reversed, MAX_BYTES), KNOWN);
}

#[test]
fn empty_lists_give_the_base_text() {
    // R-955 (3), R-741 (1)
    assert_eq!(build(&base(), MAX_BYTES), EMPTY);
}
