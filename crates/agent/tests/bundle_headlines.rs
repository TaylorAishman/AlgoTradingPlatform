//! R-956: `bundle::build` writes `headlines` ordered by `available_at` then `id`, without the
//! `id`, and counts the backfilled rows of the four record sections (D-257, D-261, D-262).

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs, EventRow, FilingRow, HeadlineRow, MacroRow};

const MAX_BYTES: usize = 1_000_000;
const EMPTY: &str = r#"{"agent_id":"agent-0123456789abcdef","backfilled":0,"created_at":"2024-03-01T22:30:00Z","cut_at":"2024-03-01T21:00:00Z","events":[],"filings":[],"fundamentals":[],"headlines":[],"macro":[],"previous_allocation":null,"prices":{},"session":"2024-03-01","strategies":[],"truncated":0,"universe":[],"version":1}"#;
const KNOWN: &str = r#"{"agent_id":"agent-0123456789abcdef","backfilled":1,"created_at":"2024-03-01T22:30:00Z","cut_at":"2024-03-01T21:00:00Z","events":[],"filings":[],"fundamentals":[],"headlines":[{"available_at":"2024-03-01T15:00:00Z","sestm":null,"stale":null,"symbol":"MSFT","text":"a"},{"available_at":"2024-03-01T15:00:00Z","sestm":0.5,"stale":false,"symbol":"AAPL","text":"b \"q\" <<< café\nx"},{"available_at":"2024-03-01T16:00:00Z","sestm":null,"stale":true,"symbol":"AAPL","text":"c"}],"macro":[],"previous_allocation":null,"prices":{},"session":"2024-03-01","strategies":[],"truncated":0,"universe":[],"version":1}"#;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn headline(
    id: i64,
    symbol: &str,
    available_at: &str,
    text: &str,
    stale: Option<bool>,
    sestm: Option<f64>,
    backfilled: bool,
) -> HeadlineRow {
    HeadlineRow {
        id,
        symbol: symbol.to_string(),
        available_at: at(available_at),
        text: text.to_string(),
        stale,
        sestm,
        backfilled,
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

fn with_headlines() -> BundleInputs {
    BundleInputs {
        headlines: vec![
            headline(
                9,
                "AAPL",
                "2024-03-01T16:00:00Z",
                "c",
                Some(true),
                Some(f64::NAN),
                false,
            ),
            headline(
                8,
                "AAPL",
                "2024-03-01T15:00:00Z",
                "b \"q\" <<< café\nx",
                Some(false),
                Some(0.5),
                false,
            ),
            headline(7, "MSFT", "2024-03-01T15:00:00Z", "a", None, None, true),
        ],
        ..base()
    }
}

#[test]
fn headlines_are_ordered_nulled_escaped_and_written_without_the_id() {
    // R-956 (1): instant then id, NaN as null, quote, line feed, `<<<` and `é` in the text.
    assert_eq!(build(&with_headlines(), MAX_BYTES), KNOWN);
}

#[test]
fn reversed_headlines_give_equal_bytes() {
    // R-956 (2)
    let mut reversed = with_headlines();
    reversed.headlines.reverse();
    assert_eq!(build(&reversed, MAX_BYTES), KNOWN);
}

#[test]
fn the_text_holds_no_id_key() {
    // R-956 (3)
    assert!(!build(&with_headlines(), MAX_BYTES).contains("\"id\""));
}

#[test]
fn backfilled_headlines_join_the_macro_event_and_filing_count() {
    // R-956 (4): the macro_rows of R-953 and the events and filings of R-955 with these
    // headlines: 2 macro + 2 events + 1 filing + 1 headline = 6.
    let mut inputs = with_headlines();
    let macro_rows = [
        ("DGS10", "2024-02-29", "4.25", "2024-03-01T20:59:59Z", true),
        ("DGS10", "2024-02-28", "4.27", "2024-03-01T20:59:59Z", false),
        (
            "CPI",
            "2024-01-31",
            "3.1 \"x\"",
            "2024-03-01T13:30:00.500Z",
            true,
        ),
        ("DGS10", "2024-02-29", "4.20", "2024-03-01T20:00:00Z", false),
    ];
    inputs.macro_rows.extend(macro_rows.into_iter().map(
        |(series, date, value, available_at, backfilled)| MacroRow {
            series: series.to_string(),
            date: date.to_string(),
            value: value.to_string(),
            available_at: at(available_at),
            backfilled,
        },
    ));
    let events = [
        ("FOMC", "2024-03-20T18:00:00Z", false),
        ("CPI", "2024-03-12T12:30:00Z", true),
        ("Auction", "2024-03-20T18:00:00Z", true),
    ];
    inputs.events.extend(
        events
            .into_iter()
            .map(|(name, scheduled_at, backfilled)| EventRow {
                name: name.to_string(),
                scheduled_at: at(scheduled_at),
                backfilled,
            }),
    );
    let filings = [
        (
            "MSFT",
            "10-Q",
            "2023-12-31",
            "2024-03-01T12:00:00Z",
            Some(0.75),
            false,
        ),
        (
            "AAPL",
            "10-Q",
            "2023-12-30",
            "2024-03-01T12:00:00Z",
            Some(f64::NAN),
            false,
        ),
        (
            "JPM",
            "10-K",
            "2023-12-31",
            "2024-03-01T11:00:00Z",
            None,
            true,
        ),
    ];
    inputs.filings.extend(filings.into_iter().map(
        |(symbol, form, period_end, available_at, sim_cosine, backfilled)| FilingRow {
            symbol: symbol.to_string(),
            form: form.to_string(),
            period_end: period_end.to_string(),
            available_at: at(available_at),
            sim_cosine,
            backfilled,
        },
    ));
    let text = build(&inputs, MAX_BYTES);
    assert!(text.starts_with(r#"{"agent_id":"agent-0123456789abcdef","backfilled":6,"#));
}

#[test]
fn no_headline_gives_the_base_text() {
    // R-956 (5), R-741 (1)
    assert_eq!(build(&base(), MAX_BYTES), EMPTY);
}
