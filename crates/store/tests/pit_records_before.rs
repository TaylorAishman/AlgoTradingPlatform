//! R-716: `records_before` returns rows available strictly before the cut, filtered by kind,
//! entity and `available_from` (inclusive), ordered by `available_at` then `id`, latest `limit`.
//! Cards: S65-X02, S157-X09, D-191 (instants kept to the nanosecond).

use std::collections::BTreeMap;

use chrono::{DateTime, Duration, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{NewRecord, RecordKind, RecordQuery};

fn cut() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, 3, 1, 21, 0, 0).unwrap()
}

fn record(kind: RecordKind, id: &str, entity: &str, at: DateTime<Utc>) -> NewRecord {
    NewRecord {
        source: "s".into(),
        kind,
        external_id: id.into(),
        entity: entity.into(),
        published_at: None,
        received_at: at,
        payload_sha256: "p".into(),
        fields: BTreeMap::new(),
    }
}

fn headline(id: &str, entity: &str, at: DateTime<Utc>) -> NewRecord {
    record(RecordKind::Headline, id, entity, at)
}

fn query(cut: DateTime<Utc>) -> RecordQuery<'static> {
    RecordQuery {
        kind: RecordKind::Headline,
        entity: None,
        cut,
        available_from: None,
        limit: 100,
    }
}

fn ids(store: &Store, q: &RecordQuery) -> Vec<String> {
    let rows = store.records_before(q).unwrap();
    rows.into_iter().map(|r| r.external_id).collect()
}

fn store_with(rows: &[NewRecord]) -> Store {
    let store = Store::open_in_memory().unwrap();
    store.put_records(rows).unwrap();
    store
}

#[test]
fn only_the_row_before_the_cut_is_returned() {
    // R-716: rows at cut - 1 s, cut, cut + 1 s
    let s = Duration::seconds(1);
    let store = store_with(&[
        headline("before", "AAPL", cut() - s),
        headline("at", "AAPL", cut()),
        headline("after", "AAPL", cut() + s),
    ]);
    assert_eq!(ids(&store, &query(cut())), ["before"]);
}

#[test]
fn limit_keeps_the_latest_rows_oldest_first() {
    // R-716: three rows before the cut, limit 2
    let m = Duration::minutes(1);
    let store = store_with(&[
        headline("c", "AAPL", cut() - m),
        headline("a", "AAPL", cut() - m * 3),
        headline("b", "AAPL", cut() - m * 2),
    ]);
    let q = RecordQuery {
        limit: 2,
        ..query(cut())
    };
    assert_eq!(ids(&store, &q), ["b", "c"]);
}

#[test]
fn equal_available_at_is_ordered_by_id_and_limit_keeps_the_later_ids() {
    // R-716: ascending by available_at then id
    let at = cut() - Duration::minutes(1);
    let store = store_with(&[
        headline("x", "AAPL", at),
        headline("y", "AAPL", at),
        headline("z", "AAPL", at),
    ]);
    assert_eq!(ids(&store, &query(cut())), ["x", "y", "z"]);
    let q = RecordQuery {
        limit: 2,
        ..query(cut())
    };
    assert_eq!(ids(&store, &q), ["y", "z"]);
}

#[test]
fn entity_filter_drops_rows_of_other_entities() {
    // R-716: entity = Some("AAPL") drops MSFT
    let at = cut() - Duration::minutes(1);
    let store = store_with(&[headline("a", "AAPL", at), headline("m", "MSFT", at)]);
    let q = RecordQuery {
        entity: Some("AAPL"),
        ..query(cut())
    };
    assert_eq!(ids(&store, &q), ["a"]);
    assert_eq!(ids(&store, &query(cut())), ["a", "m"]);
}

#[test]
fn entity_is_bound_as_a_parameter_not_text() {
    // R-716 edge: entity bound as a parameter
    let at = cut() - Duration::minutes(1);
    let store = store_with(&[headline("a", "AAPL", at)]);
    let q = RecordQuery {
        entity: Some("x' OR '1'='1"),
        ..query(cut())
    };
    assert!(ids(&store, &q).is_empty());
}

#[test]
fn available_from_equal_to_available_at_keeps_the_row() {
    // R-716: available_from is inclusive
    let at = cut() - Duration::minutes(5);
    let store = store_with(&[headline("a", "AAPL", at)]);
    let keep = RecordQuery {
        available_from: Some(at),
        ..query(cut())
    };
    assert_eq!(ids(&store, &keep), ["a"]);
    let drop = RecordQuery {
        available_from: Some(at + Duration::nanoseconds(1)),
        ..query(cut())
    };
    assert!(ids(&store, &drop).is_empty());
}

#[test]
fn kind_filter_returns_only_rows_of_that_kind() {
    // R-716: kind filing returns none of the headlines
    let at = cut() - Duration::minutes(1);
    let store = store_with(&[
        headline("h", "AAPL", at),
        record(RecordKind::Filing, "f", "AAPL", at),
    ]);
    let filing = RecordQuery {
        kind: RecordKind::Filing,
        ..query(cut())
    };
    assert_eq!(ids(&store, &filing), ["f"]);
    let event = RecordQuery {
        kind: RecordKind::Event,
        ..query(cut())
    };
    assert!(ids(&store, &event).is_empty());
}

#[test]
fn limit_zero_returns_none_and_a_larger_limit_returns_every_row() {
    // R-716 edge: limit = 0, limit above the count
    let at = cut() - Duration::minutes(1);
    let store = store_with(&[headline("a", "AAPL", at), headline("b", "AAPL", at)]);
    let zero = RecordQuery {
        limit: 0,
        ..query(cut())
    };
    assert!(ids(&store, &zero).is_empty());
    let many = RecordQuery {
        limit: u32::MAX,
        ..query(cut())
    };
    assert_eq!(ids(&store, &many), ["a", "b"]);
}

#[test]
fn an_empty_store_returns_no_rows() {
    // R-716 edge: no rows
    let store = Store::open_in_memory().unwrap();
    assert!(ids(&store, &query(cut())).is_empty());
}

#[test]
fn the_cut_compares_to_the_nanosecond() {
    // R-716 revision 3 (D-191): cut - 0.5 s and cut - 1 ns in, cut + 0.5 s out
    let store = store_with(&[
        headline("half_before", "AAPL", cut() - Duration::milliseconds(500)),
        headline("ns_before", "AAPL", cut() - Duration::nanoseconds(1)),
        headline("half_after", "AAPL", cut() + Duration::milliseconds(500)),
    ]);
    assert_eq!(ids(&store, &query(cut())), ["half_before", "ns_before"]);
}

#[test]
fn a_returned_row_carries_every_stored_column() {
    // R-716: the decoder gives back the instants and columns written
    let at = cut() - Duration::nanoseconds(123_456_789);
    let mut r = headline("a", "AAPL", at);
    r.published_at = Some(at - Duration::hours(1));
    r.fields = BTreeMap::from([("title".to_string(), "t".to_string())]);
    let store = store_with(&[r.clone()]);
    let rows = store.records_before(&query(cut())).unwrap();
    assert_eq!(rows.len(), 1);
    let row = &rows[0];
    // The first row put into an empty `records` table gets rowid 1.
    assert_eq!(row.id, 1);
    assert_eq!(row.external_id, "a");
    assert_eq!(row.kind, RecordKind::Headline);
    assert_eq!(row.entity, "AAPL");
    assert_eq!(row.source, "s");
    assert_eq!(row.published_at, r.published_at);
    assert_eq!(row.received_at, at);
    assert_eq!(row.available_at, at);
    assert!(!row.backfilled);
    assert_eq!(row.payload_sha256, "p");
    // `printf '%s' '{"title":"t"}' | sha256sum`
    assert_eq!(
        row.content_sha256,
        "fd32f01954a82d8192431bf0c8d2fe22d8c10a9d62a1f4aad96228b065e6cc65"
    );
    assert_eq!(row.fields_json, r#"{"title":"t"}"#);
}

#[test]
fn each_kind_is_read_back_by_its_own_filter() {
    // R-716 edge: each kind
    let kinds = [
        (RecordKind::Observation, "observation"),
        (RecordKind::Filing, "filing"),
        (RecordKind::Fundamental, "fundamental"),
        (RecordKind::Headline, "headline"),
        (RecordKind::Event, "event"),
        (RecordKind::Document, "document"),
    ];
    let at = cut() - Duration::minutes(1);
    let rows: Vec<NewRecord> = kinds
        .iter()
        .map(|(kind, id)| record(*kind, id, "AAPL", at))
        .collect();
    let store = store_with(&rows);
    for (kind, id) in kinds {
        let q = RecordQuery {
            kind,
            ..query(cut())
        };
        let got = store.records_before(&q).unwrap();
        assert_eq!(got.len(), 1, "{id}");
        assert_eq!(got[0].external_id, id);
        assert_eq!(got[0].kind, kind);
    }
}
