//! R-1010: `last_source_fetch_ok` returns the latest `started_at` among the status-200 fetches
//! of a source, over every request key.
//! Cards: S1-X13 (store what was received, never overwrite it), D-328 (the read over every key).

use chrono::{DateTime, Duration, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::FetchLog;

fn at(h: u32, m: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, h, m, s).unwrap()
}

fn at_ns(h: u32, m: u32, s: u32, ns: i64) -> DateTime<Utc> {
    at(h, m, s) + Duration::nanoseconds(ns)
}

fn log(store: &Store, source: &str, key: &str, started_at: DateTime<Utc>, status: u16) {
    store
        .log_fetch(&FetchLog {
            source,
            request_key: key,
            started_at,
            status,
            sha256: None,
            error: None,
        })
        .unwrap();
}

fn case_two_store() -> Store {
    let store = Store::open_in_memory().unwrap();
    log(&store, "s", "/a?id=A", at(15, 0, 0), 200);
    log(&store, "s", "/a?id=B", at(15, 0, 5), 200);
    log(&store, "s", "/doc/1", at(15, 0, 2), 200);
    store
}

#[test]
fn a_source_without_a_fetch_row_has_no_last_ok() {
    // R-1010 (1)
    let store = Store::open_in_memory().unwrap();
    assert_eq!(store.last_source_fetch_ok("s").unwrap(), None);
}

#[test]
fn the_latest_status_200_over_every_key_is_returned_and_keys_stay_exact() {
    // R-1010 (2)
    let store = case_two_store();
    assert_eq!(store.last_source_fetch_ok("s").unwrap(), Some(at(15, 0, 5)));
    assert_eq!(
        store.last_fetch_ok("s", "/a?id=A").unwrap(),
        Some(at(15, 0, 0))
    );
    assert_eq!(store.last_fetch_ok("s", "/a?id={series}").unwrap(), None);
}

#[test]
fn statuses_other_than_200_do_not_count() {
    // R-1010 (3)
    let store = Store::open_in_memory().unwrap();
    log(&store, "s", "/a", at(15, 0, 0), 200);
    log(&store, "s", "/b", at(16, 0, 0), 500);
    log(&store, "s", "/a", at(17, 0, 0), 0);
    log(&store, "s", "/c", at(18, 0, 0), 201);
    assert_eq!(store.last_source_fetch_ok("s").unwrap(), Some(at(15, 0, 0)));
}

#[test]
fn only_non_200_rows_give_none() {
    // R-1010 (3), the last three rows alone
    let store = Store::open_in_memory().unwrap();
    log(&store, "s", "/b", at(16, 0, 0), 500);
    log(&store, "s", "/a", at(17, 0, 0), 0);
    log(&store, "s", "/c", at(18, 0, 0), 201);
    assert_eq!(store.last_source_fetch_ok("s").unwrap(), None);
}

#[test]
fn source_names_match_byte_for_byte() {
    // R-1010 (4)
    let store = Store::open_in_memory().unwrap();
    log(&store, "t", "/a", at(15, 0, 0), 200);
    log(&store, "s2", "/a", at(15, 0, 1), 200);
    log(&store, "S", "/a", at(15, 0, 2), 200);
    assert_eq!(store.last_source_fetch_ok("s").unwrap(), None);
    assert_eq!(store.last_source_fetch_ok("t").unwrap(), Some(at(15, 0, 0)));
}

#[test]
fn the_greatest_started_at_wins_over_the_greatest_id() {
    // R-1010 (5)
    let store = Store::open_in_memory().unwrap();
    log(&store, "s", "/a", at(16, 0, 0), 200);
    log(&store, "s", "/b", at(15, 0, 0), 200);
    assert_eq!(store.last_source_fetch_ok("s").unwrap(), Some(at(16, 0, 0)));
}

#[test]
fn the_instant_is_kept_to_the_nanosecond() {
    // R-1010 (6), D-191
    let store = Store::open_in_memory().unwrap();
    log(&store, "s", "/a", at_ns(15, 0, 0, 1), 200);
    log(&store, "s", "/b", at_ns(15, 0, 0, 2), 200);
    assert_eq!(
        store.last_source_fetch_ok("s").unwrap(),
        Some(at_ns(15, 0, 0, 2))
    );
}

#[test]
fn the_empty_key_and_a_url_key_with_a_space_and_non_ascii_count() {
    // R-1010 (7)
    let alone = Store::open_in_memory().unwrap();
    log(&alone, "s", "", at(15, 0, 0), 200);
    assert_eq!(alone.last_source_fetch_ok("s").unwrap(), Some(at(15, 0, 0)));

    let store = Store::open_in_memory().unwrap();
    log(&store, "s", "", at(15, 0, 0), 200);
    log(
        &store,
        "s",
        "https://data.example.invalid/doc/é?x=a b",
        at(15, 0, 1),
        200,
    );
    assert_eq!(store.last_source_fetch_ok("s").unwrap(), Some(at(15, 0, 1)));
}

#[test]
fn two_reads_agree_and_write_nothing() {
    // R-1010 (8)
    let store = case_two_store();
    let first = store.last_source_fetch_ok("s").unwrap();
    let second = store.last_source_fetch_ok("s").unwrap();
    assert_eq!(first, Some(at(15, 0, 5)));
    assert_eq!(second, Some(at(15, 0, 5)));
    assert_eq!(
        store.last_fetch_ok("s", "/doc/1").unwrap(),
        Some(at(15, 0, 2))
    );
}

#[test]
fn the_empty_source_name_is_a_name() {
    // R-1010 (8)
    let store = Store::open_in_memory().unwrap();
    log(&store, "", "/a", at(15, 0, 0), 200);
    assert_eq!(store.last_source_fetch_ok("").unwrap(), Some(at(15, 0, 0)));
    assert_eq!(store.last_source_fetch_ok("s").unwrap(), None);
}
