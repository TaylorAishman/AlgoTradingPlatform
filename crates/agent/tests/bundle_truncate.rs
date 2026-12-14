//! R-743: `bundle::build` keeps the text within `max_bytes` by dropping the oldest headlines
//! (order of Arch 6.9: `available_at`, then `id`), counts them in `truncated`, and counts
//! `backfilled` over the kept rows only (D-156, D-261).

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::bundle::{build, BundleInputs, HeadlineRow, MacroRow};
use serde_json::Value;

const MAX_BYTES: usize = 1_000_000;

fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

fn headline(id: i64, available_at: &str, text: String, backfilled: bool) -> HeadlineRow {
    HeadlineRow {
        id,
        symbol: "AAPL".to_string(),
        available_at: at(available_at),
        text,
        stale: None,
        sestm: None,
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

/// 400 characters, the first three being the index so that every text is distinct.
fn long_text(index: i64) -> String {
    format!("{index:03}{}", "x".repeat(397))
}

/// `count` headlines of 400 characters, one minute apart, the id and the text following the age.
fn hundred(count: i64) -> BundleInputs {
    let first = at("2024-03-01T08:00:00Z");
    BundleInputs {
        headlines: (0..count)
            .map(|index| HeadlineRow {
                available_at: first + Duration::minutes(index),
                ..headline(index, "2024-03-01T08:00:00Z", long_text(index), false)
            })
            .collect(),
        ..base()
    }
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).expect("the bundle is JSON")
}

fn kept_texts(parsed: &Value) -> Vec<String> {
    parsed["headlines"]
        .as_array()
        .expect("headlines is an array")
        .iter()
        .map(|row| row["text"].as_str().expect("a text").to_string())
        .collect()
}

#[test]
fn a_hundred_long_headlines_are_cut_to_the_latest_within_the_limit() {
    // R-743 (1): 100 headlines of 400 characters, max_bytes = 20000.
    let text = build(&hundred(100), 20_000);
    assert!(text.len() <= 20_000, "{} bytes", text.len());
    let parsed = parse(&text);
    let kept = kept_texts(&parsed);
    let dropped = 100 - kept.len() as u64;
    assert!(dropped > 0 && !kept.is_empty());
    assert_eq!(parsed["truncated"].as_u64(), Some(dropped));
    let latest: Vec<String> = (dropped as i64..100).map(long_text).collect();
    assert_eq!(kept, latest);
}

#[test]
fn only_as_many_headlines_are_dropped_as_the_limit_needs() {
    // R-743 (1): the output is at most max_bytes; one byte less drops exactly one more.
    let inputs = hundred(100);
    let first = build(&inputs, 20_000);
    let dropped = parse(&first)["truncated"].as_u64().expect("a count");
    let tighter = build(&inputs, first.len() - 1);
    assert_eq!(parse(&tighter)["truncated"].as_u64(), Some(dropped + 1));
    assert_eq!(build(&inputs, first.len()), first);
}

#[test]
fn a_large_limit_drops_nothing() {
    // R-743 (2): max_bytes large enough, truncated == 0.
    let text = build(&hundred(100), MAX_BYTES);
    let parsed = parse(&text);
    assert_eq!(parsed["truncated"].as_u64(), Some(0));
    assert_eq!(kept_texts(&parsed).len(), 100);
}

#[test]
fn a_bundle_over_the_limit_without_headlines_is_returned_with_empty_headlines() {
    // R-743 (3): the bundle without any headline is still over the limit.
    let text = build(&hundred(3), 100);
    assert!(text.len() > 100);
    let parsed = parse(&text);
    assert_eq!(parsed["headlines"], Value::Array(vec![]));
    assert_eq!(parsed["truncated"].as_u64(), Some(3));
}

#[test]
fn the_lower_id_is_dropped_first_when_two_headlines_share_the_instant() {
    // R-743 (D-261): the oldest is the first in the order `available_at`, then `id`.
    let same = "2024-03-01T15:00:00Z";
    let both = BundleInputs {
        headlines: vec![
            headline(2, same, long_text(2), false),
            headline(1, same, long_text(1), false),
        ],
        ..base()
    };
    let only_second = BundleInputs {
        headlines: vec![headline(2, same, long_text(2), false)],
        ..base()
    };
    let limit = build(&only_second, MAX_BYTES).len();
    let parsed = parse(&build(&both, limit));
    assert_eq!(kept_texts(&parsed), vec![long_text(2)]);
    assert_eq!(parsed["truncated"].as_u64(), Some(1));
}

#[test]
fn backfilled_counts_the_kept_rows_only() {
    // R-743 (D-261): the dropped oldest headline is the only flagged row, so backfilled is 0;
    // a flagged row that is kept still counts.
    let early = "2024-03-01T10:00:00Z";
    let late = "2024-03-01T11:00:00Z";
    let flagged_oldest = BundleInputs {
        headlines: vec![
            headline(1, early, long_text(1), true),
            headline(2, late, long_text(2), false),
        ],
        ..base()
    };
    let limit = build(
        &BundleInputs {
            headlines: vec![headline(2, late, long_text(2), false)],
            ..base()
        },
        MAX_BYTES,
    )
    .len();
    let dropped = parse(&build(&flagged_oldest, limit));
    assert_eq!(dropped["truncated"].as_u64(), Some(1));
    assert_eq!(dropped["backfilled"].as_u64(), Some(0));

    let flagged_latest = BundleInputs {
        headlines: vec![
            headline(1, early, long_text(1), false),
            headline(2, late, long_text(2), true),
        ],
        macro_rows: vec![MacroRow {
            series: "DGS10".to_string(),
            date: "2024-02-29".to_string(),
            value: "4.25".to_string(),
            available_at: at("2024-03-01T09:00:00Z"),
            backfilled: true,
        }],
        ..base()
    };
    let kept = parse(&build(&flagged_latest, MAX_BYTES));
    assert_eq!(kept["truncated"].as_u64(), Some(0));
    assert_eq!(kept["backfilled"].as_u64(), Some(2));
}
