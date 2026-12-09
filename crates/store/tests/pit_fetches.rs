//! R-713: `put_payload` stores a body once under its hash and keeps the first receive time.
//! R-714: `last_fetch_ok` returns the latest `started_at` of a status 200 fetch.
//! Cards: S1-X13 (store what was received, never overwrite it), D-191 (nine-digit instants),
//! D-124.

use chrono::{DateTime, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{FetchLog, NewPayload};

const ONE_MIB: usize = 1024 * 1024;

fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, h, m, s).unwrap()
}

fn payload<'a>(sha256: &'a str, received_at: DateTime<Utc>, body: &'a [u8]) -> NewPayload<'a> {
    NewPayload {
        sha256,
        source: "s",
        request_key: "k",
        received_at,
        body,
    }
}

fn fetch<'a>(
    source: &'a str,
    request_key: &'a str,
    started_at: DateTime<Utc>,
    status: u16,
    error: Option<&'a str>,
) -> FetchLog<'a> {
    FetchLog {
        source,
        request_key,
        started_at,
        status,
        sha256: None,
        error,
    }
}

#[test]
fn first_put_payload_returns_true_and_second_of_the_same_hash_returns_false() {
    // R-713
    let store = Store::open_in_memory().unwrap();
    assert!(store
        .put_payload(&payload("h1", at(15, 0, 5), &[0xff, 0x00, 0x41]))
        .unwrap());
    assert!(!store
        .put_payload(&payload("h1", at(15, 0, 9), &[0xff, 0x00, 0x41]))
        .unwrap());
}

#[test]
fn payload_returns_bytes_that_are_not_utf8_unchanged() {
    // R-713
    let store = Store::open_in_memory().unwrap();
    store
        .put_payload(&payload("h1", at(15, 0, 5), &[0xff, 0x00, 0x41]))
        .unwrap();
    assert_eq!(store.payload("h1").unwrap(), Some(vec![0xff, 0x00, 0x41]));
}

#[test]
fn payload_of_an_unknown_hash_is_none() {
    // R-713
    let store = Store::open_in_memory().unwrap();
    assert_eq!(store.payload("missing").unwrap(), None);
}

#[test]
fn an_empty_body_is_stored() {
    // R-713
    let store = Store::open_in_memory().unwrap();
    assert!(store.put_payload(&payload("e", at(15, 0, 5), &[])).unwrap());
    assert_eq!(store.payload("e").unwrap(), Some(Vec::new()));
}

#[test]
fn a_body_of_one_mebibyte_round_trips() {
    // R-713 edge case
    let store = Store::open_in_memory().unwrap();
    let body: Vec<u8> = (0..ONE_MIB).map(|i| (i % 251) as u8).collect();
    assert!(store
        .put_payload(&payload("big", at(15, 0, 5), &body))
        .unwrap());
    assert_eq!(store.payload("big").unwrap(), Some(body));
}

#[test]
fn second_put_keeps_the_first_received_at_and_the_first_body() {
    // R-713, S1-X13
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    assert!(store
        .put_payload(&payload("h1", at(15, 0, 5), &[1]))
        .unwrap());
    assert!(!store
        .put_payload(&payload("h1", at(16, 0, 0), &[2]))
        .unwrap());
    let conn = rusqlite::Connection::open(&path).unwrap();
    let (received_at, body): (String, Vec<u8>) = conn
        .query_row(
            "SELECT received_at, body FROM payloads WHERE sha256 = 'h1'",
            [],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(received_at, "2024-03-01T15:00:05.000000000Z");
    assert_eq!(body, vec![1]);
}

#[test]
fn last_fetch_ok_returns_the_started_at_of_the_only_status_200_fetch() {
    // R-714
    let store = Store::open_in_memory().unwrap();
    let (t1, t2, t3) = (at(10, 0, 0), at(11, 0, 0), at(12, 0, 0));
    store.log_fetch(&fetch("s", "k", t1, 200, None)).unwrap();
    store.log_fetch(&fetch("s", "k", t2, 500, None)).unwrap();
    store
        .log_fetch(&fetch("s", "k", t3, 0, Some("connection refused")))
        .unwrap();
    assert_eq!(store.last_fetch_ok("s", "k").unwrap(), Some(t1));
}

#[test]
fn last_fetch_ok_returns_the_later_of_two_status_200_fetches() {
    // R-714 edge case
    let store = Store::open_in_memory().unwrap();
    store
        .log_fetch(&fetch("s", "k", at(11, 0, 0), 200, None))
        .unwrap();
    store
        .log_fetch(&fetch("s", "k", at(10, 0, 0), 200, None))
        .unwrap();
    assert_eq!(store.last_fetch_ok("s", "k").unwrap(), Some(at(11, 0, 0)));
}

#[test]
fn last_fetch_ok_is_none_without_a_row_or_for_another_request_key_or_source() {
    // R-714
    let store = Store::open_in_memory().unwrap();
    assert_eq!(store.last_fetch_ok("s", "k").unwrap(), None);
    store
        .log_fetch(&fetch("s", "k", at(10, 0, 0), 200, None))
        .unwrap();
    assert_eq!(store.last_fetch_ok("s", "other").unwrap(), None);
    assert_eq!(store.last_fetch_ok("t", "k").unwrap(), None);
}

#[test]
fn last_fetch_ok_is_none_when_only_failed_fetches_exist() {
    // R-714 edge case: status 0
    let store = Store::open_in_memory().unwrap();
    store
        .log_fetch(&fetch("s", "k", at(10, 0, 0), 0, Some("timeout")))
        .unwrap();
    assert_eq!(store.last_fetch_ok("s", "k").unwrap(), None);
}

#[test]
fn last_fetch_ok_keeps_the_second_precision_of_started_at() {
    // R-714 edge case
    let store = Store::open_in_memory().unwrap();
    store
        .log_fetch(&fetch("s", "k", at(10, 0, 1), 200, None))
        .unwrap();
    store
        .log_fetch(&fetch("s", "k", at(10, 0, 2), 200, None))
        .unwrap();
    assert_eq!(store.last_fetch_ok("s", "k").unwrap(), Some(at(10, 0, 2)));
}

#[test]
fn log_fetch_returns_a_new_id_each_call_and_keeps_the_error() {
    // R-714
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("pit.db");
    let store = Store::open(&path).unwrap();
    let a = store
        .log_fetch(&fetch(
            "s",
            "k",
            at(10, 0, 0),
            0,
            Some("connection refused"),
        ))
        .unwrap();
    let b = store
        .log_fetch(&fetch("s", "k", at(11, 0, 0), 200, None))
        .unwrap();
    assert_ne!(a, b);
    let conn = rusqlite::Connection::open(&path).unwrap();
    let (status, error): (i64, Option<String>) = conn
        .query_row(
            "SELECT status, error FROM fetches WHERE id = ?1",
            [a],
            |r| Ok((r.get(0)?, r.get(1)?)),
        )
        .unwrap();
    assert_eq!(status, 0);
    assert_eq!(error.as_deref(), Some("connection refused"));
    let error_b: Option<String> = conn
        .query_row("SELECT error FROM fetches WHERE id = ?1", [b], |r| r.get(0))
        .unwrap();
    assert_eq!(error_b, None);
}
