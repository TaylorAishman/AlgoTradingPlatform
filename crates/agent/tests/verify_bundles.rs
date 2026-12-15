//! R-757: `verify_bundles` rebuilds each stored bundle of the agent ID and lists the hashes whose
//! stored body differs byte for byte (D-153, S65-F03, D-183).

mod common;

use std::collections::BTreeMap;
use std::path::PathBuf;

use chrono::NaiveDate;
use common::{at, Setup};
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::run::verify_bundles;
use pt_core::money::Price;
use pt_core::types::{Adjustment, Bar, Symbol};
use pt_store::agent::{BundleRow, NewBundle};
use pt_store::db::Store;
use pt_store::market::BarRow;
use pt_store::pit::{NewRecord, RecordKind};
use rust_decimal::Decimal;

/// A store file in the system temp directory, removed when the guard drops.
struct TempDb(PathBuf);

impl TempDb {
    fn new(name: &str) -> TempDb {
        let path =
            std::env::temp_dir().join(format!("verify_bundles_{}_{name}.db", std::process::id()));
        TempDb(path)
    }
}

impl Drop for TempDb {
    fn drop(&mut self) {
        std::fs::remove_file(&self.0).expect("the store file is removed");
    }
}

fn day(text: &str) -> NaiveDate {
    text.parse().expect("a date")
}

fn bar(symbol: &str, date: &str, close: &str) -> BarRow {
    let price = Price::new(close.parse::<Decimal>().expect("a decimal")).expect("a price");
    BarRow {
        bar: Bar {
            symbol: Symbol::new(symbol).expect("a symbol"),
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

fn observation(external_id: &str, entity: &str, received: &str) -> NewRecord {
    NewRecord {
        source: "fred".into(),
        kind: RecordKind::Observation,
        external_id: external_id.into(),
        entity: entity.into(),
        published_at: None,
        received_at: at(received),
        payload_sha256: "p".into(),
        fields: BTreeMap::from([("value".to_string(), "1".to_string())]),
    }
}

/// A setup on a file store holding sessions, bars and one record known before the cut.
fn setup(db: &TempDb) -> Setup {
    let mut s = Setup::new();
    s.store = Store::open(&db.0).expect("a file store");
    s.store
        .put_sessions(&[day("2024-02-28"), day("2024-02-29"), day("2024-03-01")])
        .expect("sessions");
    s.store
        .upsert_bars(
            &[
                bar("SPY", "2024-02-29", "500"),
                bar("SPY", "2024-03-01", "502"),
            ],
            at("2024-03-01T20:00:00Z"),
        )
        .expect("bars");
    s.store
        .put_records(&[observation("a", "DGS10", "2024-02-29T12:00:00Z")])
        .expect("records");
    s
}

/// The bundle row with one ASCII letter of its body changed in case, stored under its own hash.
fn tamper(row: &BundleRow) -> (String, Vec<u8>) {
    let mut body = row.body.clone();
    let at_letter = body
        .iter()
        .position(u8::is_ascii_lowercase)
        .expect("a lowercase letter in the body");
    body[at_letter] = body[at_letter].to_ascii_uppercase();
    assert_ne!(body, row.body);
    let hash = sha256_hex(std::str::from_utf8(&body).expect("utf-8"));
    assert_ne!(hash, row.sha256);
    (hash, body)
}

fn insert(second: &Store, row: &BundleRow, agent_id: &str, hash: &str, body: &[u8]) {
    let stored = second
        .put_bundle(&NewBundle {
            sha256: hash,
            agent_id,
            session: row.session,
            cut_at: row.cut_at,
            created_at: row.created_at,
            version: BUNDLE_VERSION,
            body,
        })
        .expect("bundle inserted");
    assert!(stored, "the tampered row is new");
}

#[test]
fn a_store_without_a_bundle_lists_nothing() {
    // R-757 edge row: no bundle, empty list.
    let s = Setup::new();
    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(Vec::new()));
}

#[test]
fn a_bundle_proposed_and_untouched_is_not_listed_after_later_ticks() {
    // R-757: after R-751 the list is empty, also after records and bar versions are added.
    let db = TempDb::new("later");
    let s = setup(&db);
    s.propose(&common::empty_view).expect("propose");
    assert_eq!(s.mock.requests().len(), 2);
    assert_eq!(
        s.store.bundles(Some(&s.agent_id())).expect("bundles").len(),
        1
    );
    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(Vec::new()));

    s.store
        .upsert_bars(
            &[
                bar("SPY", "2024-03-01", "999"),
                bar("SPY", "2024-03-04", "503"),
            ],
            at("2024-03-04T20:00:00Z"),
        )
        .expect("later bars");
    s.store
        .put_records(&[
            observation("b", "DGS10", "2024-03-04T12:00:00Z"),
            observation("c", "DGS2", "2024-03-04T12:00:00Z"),
        ])
        .expect("later records");

    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(Vec::new()));
}

#[test]
fn a_row_inserted_by_a_second_connection_with_one_byte_changed_is_listed() {
    // R-757: the changed row's hash is returned; the intact row is not.
    let db = TempDb::new("tampered");
    let s = setup(&db);
    s.propose(&common::empty_view).expect("propose");
    let id = s.agent_id();
    let stored = s.store.bundles(Some(&id)).expect("bundles");
    assert_eq!(stored.len(), 1);
    let (hash, body) = tamper(&stored[0]);
    let second = Store::open(&db.0).expect("a second connection");
    insert(&second, &stored[0], &id, &hash, &body);

    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(vec![hash]));
}

#[test]
fn a_changed_row_of_another_agent_id_is_not_listed() {
    // Arch 6.9: only the bundles of the current agent ID are rebuilt.
    let db = TempDb::new("other_agent");
    let s = setup(&db);
    s.propose(&common::empty_view).expect("propose");
    let stored = s.store.bundles(Some(&s.agent_id())).expect("bundles");
    let (hash, body) = tamper(&stored[0]);
    let second = Store::open(&db.0).expect("a second connection");
    insert(&second, &stored[0], "agent-ffffffffffffffff", &hash, &body);

    assert_eq!(verify_bundles(&s.store, &s.cfg), Ok(Vec::new()));
}
