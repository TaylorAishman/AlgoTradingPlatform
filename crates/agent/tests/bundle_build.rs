//! R-741: `bundle::build` writes the sixteen keys of Arch 6.9 "Bundle, exact" (D-133, D-261).

use chrono::{DateTime, Duration, NaiveDate, Utc};
use pt_agent::bundle::{
    build, instant_text, sha256_hex, BundleInputs, EventRow, FilingRow, FundamentalRow,
    HeadlineRow, MacroRow, PriceRow, StrategyRow, UniverseRow, BUNDLE_VERSION,
};
use pt_agent::proposal::Allocation;
use rust_decimal::Decimal;
use std::collections::BTreeMap;
use std::fmt::Debug;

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

fn derives<T: Debug + Clone + PartialEq>(value: &T) {
    assert_eq!(&value.clone(), value);
    assert!(!format!("{value:?}").is_empty());
}

#[test]
fn empty_inputs_give_the_known_307_bytes_twice() {
    let text = build(&base(), MAX_BYTES);
    assert_eq!(text.len(), 307);
    assert_eq!(text, KNOWN);
    assert_eq!(build(&base(), MAX_BYTES), text);
}

#[test]
fn text_parses_to_the_sixteen_keys_with_version_one() {
    let value: serde_json::Value = serde_json::from_str(&build(&base(), MAX_BYTES)).expect("json");
    let keys: Vec<&str> = value
        .as_object()
        .expect("an object")
        .keys()
        .map(String::as_str)
        .collect();
    assert_eq!(
        keys,
        [
            "agent_id",
            "backfilled",
            "created_at",
            "cut_at",
            "events",
            "filings",
            "fundamentals",
            "headlines",
            "macro",
            "previous_allocation",
            "prices",
            "session",
            "strategies",
            "truncated",
            "universe",
            "version"
        ]
    );
    assert_eq!(BUNDLE_VERSION, 1);
    assert_eq!(value["version"], serde_json::json!(BUNDLE_VERSION));
}

#[test]
fn identity_text_is_escaped_and_instants_keep_their_fraction() {
    let mut inputs = base();
    inputs.agent_id = "a\"b\\c\né<<<".to_string();
    inputs.created_at = at("2024-03-01T22:30:00.250Z");
    let text = build(&inputs, MAX_BYTES);
    assert!(text.starts_with(
        r#"{"agent_id":"a\"b\\c\né<<<","backfilled":0,"created_at":"2024-03-01T22:30:00.250Z","#
    ));
    let value: serde_json::Value = serde_json::from_str(&text).expect("json");
    assert_eq!(value["agent_id"], "a\"b\\c\né<<<");
}

#[test]
fn instant_text_uses_the_fewest_fraction_digits() {
    let t0 = at("2024-03-01T21:00:00Z");
    assert_eq!(instant_text(t0), "2024-03-01T21:00:00Z");
    assert_eq!(
        instant_text(t0 + Duration::milliseconds(500)),
        "2024-03-01T21:00:00.500Z"
    );
    assert_eq!(
        instant_text(t0 + Duration::microseconds(1500)),
        "2024-03-01T21:00:00.001500Z"
    );
    assert_eq!(
        instant_text(t0 + Duration::nanoseconds(1)),
        "2024-03-01T21:00:00.000000001Z"
    );
}

#[test]
fn sha256_hex_matches_the_known_answers() {
    assert_eq!(
        sha256_hex(""),
        "e3b0c44298fc1c149afbf4c8996fb92427ae41e4649b934ca495991b7852b855"
    );
    assert_eq!(
        sha256_hex("abc"),
        "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"
    );
    assert_eq!(
        sha256_hex(KNOWN),
        "3cdb278fc757050f16494011caccdef0b1058ffb42c582089c1e0a24fdea385d"
    );
}

#[test]
fn the_nine_types_are_built_by_literal_and_derive_debug_clone_partial_eq() {
    let t = at("2024-03-01T20:00:00Z");
    let date = NaiveDate::from_ymd_opt(2024, 2, 29).expect("a date");
    derives(&UniverseRow {
        symbol: "SPY".to_string(),
        kind: "etf".to_string(),
    });
    derives(&StrategyRow {
        id: "tsmom-v1".to_string(),
        allocatable: true,
    });
    derives(&PriceRow {
        symbol: "SPY".to_string(),
        date,
        close: 508.0,
    });
    derives(&MacroRow {
        series: "CPI".to_string(),
        date: "2024-01".to_string(),
        value: "3.1".to_string(),
        available_at: t,
        backfilled: false,
    });
    derives(&EventRow {
        name: "FOMC".to_string(),
        scheduled_at: t,
        backfilled: true,
    });
    derives(&FilingRow {
        symbol: "SPY".to_string(),
        form: "10-K".to_string(),
        period_end: "2023-12-31".to_string(),
        available_at: t,
        sim_cosine: Some(0.5),
        backfilled: false,
    });
    derives(&FundamentalRow {
        symbol: "SPY".to_string(),
        gpa: 0.3,
        period_end: "2023-12-31".to_string(),
    });
    derives(&HeadlineRow {
        id: 7,
        symbol: "SPY".to_string(),
        available_at: t,
        text: "up".to_string(),
        stale: Some(false),
        sestm: None,
        backfilled: false,
    });
    let mut full = base();
    full.previous_allocation = Some(Allocation {
        weights: BTreeMap::new(),
        cash: Decimal::ONE,
    });
    derives(&full);
}
