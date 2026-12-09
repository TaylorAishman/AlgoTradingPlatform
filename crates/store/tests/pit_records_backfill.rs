//! R-911: `put_records` sets `backfilled` only against the first status-200 fetch of the
//! record's source. Card: D-134 (backfilled = published before the source's first fetch
//! started). Each case is a fresh store; `backfilled` is read through `records_before`.

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{FetchLog, NewRecord, RecordKind, RecordQuery};

fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, h, m, s).unwrap()
}

/// Fetches as `(source, started_at, status)`, logged in order; then one record of
/// `source` published at `published`, received 16:00:00Z. Returns its `backfilled`.
fn backfilled(
    fetches: &[(&str, DateTime<Utc>, u16)],
    source: &str,
    published: Option<DateTime<Utc>>,
) -> bool {
    let store = Store::open_in_memory().unwrap();
    fetches
        .iter()
        .try_for_each(|(s, started_at, status)| {
            store
                .log_fetch(&FetchLog {
                    source: s,
                    request_key: "k",
                    started_at: *started_at,
                    status: *status,
                    sha256: None,
                    error: None,
                })
                .map(|_| ())
        })
        .unwrap();
    let stats = store
        .put_records(&[NewRecord {
            source: source.into(),
            kind: RecordKind::Headline,
            external_id: "1".into(),
            entity: "AAPL".into(),
            published_at: published,
            received_at: at(16, 0, 0),
            payload_sha256: "p".into(),
            fields: BTreeMap::new(),
        }])
        .unwrap();
    assert_eq!((stats.inserted, stats.duplicates), (1, 0));
    let rows = store
        .records_before(&RecordQuery {
            kind: RecordKind::Headline,
            entity: None,
            cut: Utc.with_ymd_and_hms(2024, 3, 2, 0, 0, 0).unwrap(),
            available_from: None,
            limit: 10,
        })
        .unwrap();
    assert_eq!(rows.len(), 1);
    rows[0].backfilled
}

#[test]
fn status_500_fetch_starts_no_clock() {
    // R-911 (a)
    assert!(!backfilled(
        &[("s", at(15, 0, 0), 500)],
        "s",
        Some(at(14, 0, 0))
    ));
}

#[test]
fn status_0_fetch_starts_no_clock_and_first_status_200_counts() {
    // R-911 (b)
    let f = [("s", at(13, 0, 0), 0), ("s", at(15, 0, 0), 200)];
    assert!(backfilled(&f, "s", Some(at(14, 0, 0))));
    assert!(backfilled(&f, "s", Some(at(12, 0, 0))));
    assert!(!backfilled(&f, "s", Some(at(15, 30, 0))));
    assert!(!backfilled(&f, "s", None));
}

#[test]
fn earliest_started_at_of_status_200_wins_over_lower_id() {
    // R-911 (c)
    let f = [("s", at(15, 0, 0), 200), ("s", at(13, 0, 0), 200)];
    assert!(!backfilled(&f, "s", Some(at(14, 0, 0))));
    assert!(backfilled(&f, "s", Some(at(12, 59, 59))));
}

#[test]
fn published_at_the_fetch_start_is_not_backfilled_one_nanosecond_earlier_is() {
    // R-911 (d)
    assert!(!backfilled(
        &[("s", at(15, 0, 0), 200)],
        "s",
        Some(at(15, 0, 0))
    ));
    let later = at(15, 0, 0) + Duration::nanoseconds(1);
    assert!(backfilled(&[("s", later, 200)], "s", Some(at(15, 0, 0))));
}

#[test]
fn no_fetch_row_is_not_backfilled() {
    // R-911 (e)
    assert!(!backfilled(&[], "s", Some(at(14, 0, 0))));
}

#[test]
fn a_fetch_of_another_source_does_not_count() {
    // R-911 (f)
    let f = [("t", at(15, 0, 0), 200)];
    assert!(!backfilled(&f, "s", Some(at(14, 0, 0))));
    assert!(backfilled(&f, "t", Some(at(14, 0, 0))));
}
