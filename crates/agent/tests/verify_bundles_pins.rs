//! R-1035, R-1036: `verify_bundles` lists the differing hashes in the order of `Store::bundles`
//! and lists a stored body it cannot read without an error and without hiding another mismatch
//! (D-343, D-153).

mod common;

use chrono::NaiveDate;
use common::{at, Setup};
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::run::propose;
use pt_agent::run::verify_bundles;
use pt_core::clock::FixedClock;
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::agent::{BundleRow, NewBundle};
use pt_store::market::BarRow;
use rust_decimal::Decimal;

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn bar(date: &str, close: &str) -> BarRow {
    let price = Price::new(close.parse::<Decimal>().expect("a decimal")).expect("a price");
    BarRow {
        bar: Bar {
            symbol: Symbol::new("SPY").expect("a symbol"),
            date: day(date),
            open: price,
            high: price,
            low: price,
            close: price,
            volume: 1,
        },
        adjustment: Adjustment::All,
        feed: "sip".to_string(),
    }
}

/// A setup with sessions and bars of 2024-03-01 and 2024-03-04, no bundle yet.
fn setup() -> Setup {
    let s = Setup::new();
    s.store
        .put_sessions(&[day("2024-02-29"), day("2024-03-01"), day("2024-03-04")])
        .expect("sessions");
    s.store
        .upsert_bars(
            &[
                bar("2024-02-29", "500"),
                bar("2024-03-01", "502"),
                bar("2024-03-04", "503"),
            ],
            at("2024-03-04T20:00:00Z"),
        )
        .expect("bars");
    s
}

/// `propose` for `session` with a clock at `now`.
fn propose_on(s: &Setup, session: &str, now: &str) {
    propose(
        &s.store,
        &s.cfg,
        &s.client,
        &common::empty_view,
        &common::allowlist(),
        day(session),
        &FixedClock(at(now)),
    )
    .expect("propose");
}

/// The only stored bundle of the fixture after `propose` for 2024-03-01.
fn only_row(s: &Setup) -> BundleRow {
    s.propose(&common::empty_view).expect("propose");
    let mut rows = s.store.bundles(Some(&s.agent_id())).expect("bundles");
    assert_eq!(rows.len(), 1);
    rows.remove(0)
}

/// The row body with the lower-case letter at index `nth` of its letters turned to upper case.
fn changed_body(row: &BundleRow, nth: usize) -> Vec<u8> {
    let mut body = row.body.clone();
    let position = body
        .iter()
        .enumerate()
        .filter(|(_, b)| b.is_ascii_lowercase())
        .map(|(i, _)| i)
        .nth(nth)
        .expect("a lower-case letter in the body");
    body[position] = body[position].to_ascii_uppercase();
    assert_ne!(body, row.body);
    body
}

/// Puts a body under the agent ID of the fixture with the session, cut, time and version of `row`.
fn put(s: &Setup, row: &BundleRow, hash: &str, body: &[u8]) {
    let stored = s
        .store
        .put_bundle(&NewBundle {
            sha256: hash,
            agent_id: &s.agent_id(),
            session: row.session,
            cut_at: row.cut_at,
            created_at: row.created_at,
            version: BUNDLE_VERSION,
            body,
        })
        .expect("bundle put");
    assert!(stored, "the row is new");
}

/// Puts a changed copy of `row` under the hash of its text and returns that hash.
fn put_changed_copy(s: &Setup, row: &BundleRow, nth: usize) -> String {
    let body = changed_body(row, nth);
    let hash = sha256_hex(std::str::from_utf8(&body).expect("utf-8"));
    assert_ne!(hash, row.sha256);
    put(s, row, &hash, &body);
    hash
}

/// Puts a text body under `sha256_hex` of the text and returns that hash.
fn put_text(s: &Setup, row: &BundleRow, text: &str) -> String {
    let hash = sha256_hex(text);
    put(s, row, &hash, text.as_bytes());
    hash
}

#[test]
fn differing_hashes_are_listed_by_session_then_hash_whatever_the_insertion_order() {
    // R-1035: B1 (2024-03-01) and B4 (2024-03-04); T4 is put first, then T1a and T1b.
    let s = setup();
    let b1 = only_row(&s);
    propose_on(&s, "2024-03-04", "2024-03-04T22:30:00Z");
    let id = s.agent_id();
    let rows = s.store.bundles(Some(&id)).expect("bundles");
    assert_eq!(rows.len(), 2);
    let b4 = rows
        .iter()
        .find(|r| r.session == day("2024-03-04"))
        .expect("B4")
        .clone();
    assert_eq!(b1.session, day("2024-03-01"));
    assert_eq!(
        s.mock.requests().len(),
        4,
        "two seeds for each of two sessions"
    );

    let t4 = put_changed_copy(&s, &b4, 0);
    let t1a = put_changed_copy(&s, &b1, 0);
    let t1b = put_changed_copy(&s, &b1, 1);
    assert_ne!(t1a, t1b);
    let (low, high) = if t1a < t1b { (t1a, t1b) } else { (t1b, t1a) };

    let listed = verify_bundles(&s.store, &s.cfg).expect("verify_bundles is Ok");

    assert_eq!(listed, vec![low, high, t4]);
    assert!(!listed.contains(&b1.sha256));
    assert!(!listed.contains(&b4.sha256));
}

#[test]
fn every_unreadable_body_is_listed_in_ascending_hash_order_and_the_intact_row_is_not() {
    // R-1036 rows (a) to (h): eight hashes, no error, the intact row B is not listed.
    let s = setup();
    let b = only_row(&s);
    let texts = [
        "not json",
        "[]",
        "{}",
        r#"{"strategies":{}}"#,
        r#"{"strategies":[{"id":"tsmom-v1"}]}"#,
        r#"{"strategies":[{"allocatable":"true","id":"tsmom-v1"}]}"#,
        r#"{"strategies":[{"allocatable":true,"id":7}]}"#,
    ];
    let mut expected: Vec<String> = texts.iter().map(|t| put_text(&s, &b, t)).collect();
    let not_utf8 = "f".repeat(64);
    put(&s, &b, &not_utf8, &[0xFF, 0xFE]);
    expected.push(not_utf8);
    expected.sort();
    assert_eq!(expected.len(), 8);

    let listed = verify_bundles(&s.store, &s.cfg).expect("verify_bundles is Ok");

    assert_eq!(listed, expected);
    assert!(!listed.contains(&b.sha256));
}

#[test]
fn an_unreadable_row_does_not_hide_a_changed_copy_of_the_intact_row() {
    // R-1036: row (a) alone beside B and a changed copy of B: both hashes are listed.
    let s = setup();
    let b = only_row(&s);
    let unreadable = put_text(&s, &b, "not json");
    let changed = put_changed_copy(&s, &b, 0);
    let mut expected = vec![unreadable, changed];
    expected.sort();

    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(expected));
}
