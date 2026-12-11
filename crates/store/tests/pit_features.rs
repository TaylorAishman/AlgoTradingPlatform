//! R-718: `put_features` stores finite values, ignores an exact duplicate and stores a
//! batch whole or not at all; `features_known` orders by `available_at` then `id` and
//! applies `known_by` to `computed_at`.
//! Cards: data-storage (no feature item applies); decisions D-135, D-133.
//! Assumed shapes (architecture 6.3 names `NewFeature` and `FeatureRow` and gives only the
//! columns): `NewFeature<'a>` and `FeatureRow` hold one field per column of `features`,
//! `FeatureRow` adding `id: i64` and owning its texts; `version` is `u32`, `value` is `f64`.

use chrono::{DateTime, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{FeatureRow, NewFeature, PutStats};
use tempfile::TempDir;

/// The values come back through SQLite REAL unchanged; only rounding of the test literals is allowed.
const TOL: f64 = 1e-12;

fn at(y: i32, m: u32, d: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, 0, 0, 0).unwrap()
}

fn open() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    (dir, store)
}

fn feat<'a>(
    entity: &'a str,
    name: &'a str,
    period: &'a str,
    value: f64,
    available_at: DateTime<Utc>,
    computed_at: DateTime<Utc>,
    inputs: &'a str,
) -> NewFeature<'a> {
    NewFeature {
        entity,
        name,
        version: 1,
        period,
        value,
        available_at,
        computed_at,
        inputs_sha256: inputs,
    }
}

fn gpa_2022() -> NewFeature<'static> {
    feat(
        "AAPL",
        "gpa",
        "2022-09-30",
        0.25,
        at(2022, 11, 1),
        at(2022, 11, 2),
        "in1",
    )
}

fn gpa_2023() -> NewFeature<'static> {
    feat(
        "AAPL",
        "gpa",
        "2023-09-30",
        0.30,
        at(2023, 11, 1),
        at(2023, 11, 2),
        "in2",
    )
}

fn periods(rows: &[FeatureRow]) -> Vec<&str> {
    rows.iter().map(|r| r.period.as_str()).collect()
}

fn is_invalid(e: &StoreError) -> bool {
    matches!(e, StoreError::Invalid(_))
}

#[test]
fn features_known_orders_by_available_at_and_returns_every_column() {
    let (_d, s) = open();
    // Stored newest first, so the order comes from available_at and not from insertion.
    let stats = s.put_features(&[gpa_2023(), gpa_2022()]).unwrap();
    assert_eq!(
        stats,
        PutStats {
            inserted: 2,
            duplicates: 0
        }
    );
    let rows = s.features_known("AAPL", "gpa", None).unwrap();
    assert_eq!(periods(&rows), vec!["2022-09-30", "2023-09-30"]);
    let first = &rows[0];
    assert_eq!(first.entity, "AAPL");
    assert_eq!(first.name, "gpa");
    assert_eq!(first.version, 1);
    assert!((first.value - 0.25).abs() < TOL);
    assert_eq!(first.available_at, at(2022, 11, 1));
    assert_eq!(first.computed_at, at(2022, 11, 2));
    assert_eq!(first.inputs_sha256, "in1");
    assert!((rows[1].value - 0.30).abs() < TOL);
    assert_ne!(rows[0].id, rows[1].id);
}

#[test]
fn equal_available_at_is_ordered_by_id() {
    let (_d, s) = open();
    let t = at(2022, 11, 1);
    let b = feat("AAPL", "gpa", "2022-06-30", 0.2, t, t, "b");
    let a = feat("AAPL", "gpa", "2022-03-31", 0.1, t, t, "a");
    s.put_features(&[b, a]).unwrap();
    let rows = s.features_known("AAPL", "gpa", None).unwrap();
    assert_eq!(periods(&rows), vec!["2022-06-30", "2022-03-31"]);
    assert!(rows[0].id < rows[1].id);
}

#[test]
fn putting_an_exact_duplicate_again_counts_one_duplicate_and_stores_nothing() {
    let (_d, s) = open();
    s.put_features(&[gpa_2022(), gpa_2023()]).unwrap();
    let stats = s.put_features(&[gpa_2022()]).unwrap();
    assert_eq!(
        stats,
        PutStats {
            inserted: 0,
            duplicates: 1
        }
    );
    assert_eq!(s.features_known("AAPL", "gpa", None).unwrap().len(), 2);
}

#[test]
fn same_period_with_another_inputs_hash_and_value_is_a_new_row() {
    let (_d, s) = open();
    s.put_features(&[gpa_2022()]).unwrap();
    let restated = feat(
        "AAPL",
        "gpa",
        "2022-09-30",
        0.27,
        at(2023, 1, 5),
        at(2023, 1, 6),
        "in1-restated",
    );
    let stats = s.put_features(&[restated]).unwrap();
    assert_eq!(
        stats,
        PutStats {
            inserted: 1,
            duplicates: 0
        }
    );
    let rows = s.features_known("AAPL", "gpa", None).unwrap();
    assert_eq!(periods(&rows), vec!["2022-09-30", "2022-09-30"]);
    assert!((rows[0].value - 0.25).abs() < TOL);
    assert!((rows[1].value - 0.27).abs() < TOL);
    assert_eq!(rows[1].inputs_sha256, "in1-restated");
}

#[test]
fn every_version_is_returned() {
    let (_d, s) = open();
    let mut v2 = gpa_2022();
    v2.version = 2;
    v2.available_at = at(2022, 12, 1);
    let stats = s.put_features(&[gpa_2022(), v2]).unwrap();
    assert_eq!(stats.inserted, 2);
    let rows = s.features_known("AAPL", "gpa", None).unwrap();
    let versions: Vec<u32> = rows.iter().map(|r| r.version).collect();
    assert_eq!(versions, vec![1, 2]);
}

#[test]
fn a_batch_holding_nan_is_refused_and_none_of_it_is_stored() {
    let (_d, s) = open();
    let mut bad = gpa_2023();
    bad.value = f64::NAN;
    let err = s.put_features(&[gpa_2022(), bad]).unwrap_err();
    assert!(is_invalid(&err), "got {err:?}");
    assert!(s.features_known("AAPL", "gpa", None).unwrap().is_empty());
}

#[test]
fn a_batch_holding_an_infinity_is_refused_and_none_of_it_is_stored() {
    let (_d, s) = open();
    let mut pos = gpa_2023();
    pos.value = f64::INFINITY;
    let err = s.put_features(&[gpa_2022(), pos]).unwrap_err();
    assert!(is_invalid(&err), "got {err:?}");
    let mut neg = gpa_2023();
    neg.value = f64::NEG_INFINITY;
    let err = s.put_features(&[neg]).unwrap_err();
    assert!(is_invalid(&err), "got {err:?}");
    assert!(s.features_known("AAPL", "gpa", None).unwrap().is_empty());
}

#[test]
fn a_refused_batch_leaves_earlier_rows_in_place() {
    let (_d, s) = open();
    s.put_features(&[gpa_2022()]).unwrap();
    let mut bad = gpa_2023();
    bad.value = f64::NAN;
    assert!(s.put_features(&[gpa_2023(), bad]).is_err());
    let rows = s.features_known("AAPL", "gpa", None).unwrap();
    assert_eq!(periods(&rows), vec!["2022-09-30"]);
}

#[test]
fn an_empty_batch_stores_nothing_and_counts_nothing() {
    let (_d, s) = open();
    let stats = s.put_features(&[]).unwrap();
    assert_eq!(
        stats,
        PutStats {
            inserted: 0,
            duplicates: 0
        }
    );
    assert!(s.features_known("AAPL", "gpa", None).unwrap().is_empty());
}

#[test]
fn known_by_hides_a_row_computed_after_it_and_keeps_one_computed_at_it() {
    let (_d, s) = open();
    s.put_features(&[gpa_2022(), gpa_2023()]).unwrap();
    // Computed at 2022-11-02 00:00:00 exactly: shown at that second, hidden one second before.
    let at_second = at(2022, 11, 2);
    let rows = s.features_known("AAPL", "gpa", Some(at_second)).unwrap();
    assert_eq!(periods(&rows), vec!["2022-09-30"]);
    let before = at_second - chrono::Duration::seconds(1);
    assert!(s
        .features_known("AAPL", "gpa", Some(before))
        .unwrap()
        .is_empty());
    let all = s
        .features_known("AAPL", "gpa", Some(at(2023, 11, 2)))
        .unwrap();
    assert_eq!(periods(&all), vec!["2022-09-30", "2023-09-30"]);
}

#[test]
fn another_entity_or_name_returns_none() {
    let (_d, s) = open();
    s.put_features(&[gpa_2022(), gpa_2023()]).unwrap();
    assert!(s.features_known("MSFT", "gpa", None).unwrap().is_empty());
    assert!(s
        .features_known("AAPL", "sim_cosine", None)
        .unwrap()
        .is_empty());
}
