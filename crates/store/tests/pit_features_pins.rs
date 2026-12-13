//! R-942: `put_features` counts a row whose key is stored, or occurs earlier in its batch,
//! as a duplicate whatever its value, keeps the first row of that key, and accepts zero and
//! negative values. Test-only: every case passes on the code of D57.
//! Cards: data-storage (no feature item applies); decisions D-234.

use chrono::{DateTime, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{FeatureRow, NewFeature, PutStats};
use tempfile::TempDir;

/// Values come back through SQLite REAL unchanged; R-942 states 1e-12.
const TOL: f64 = 1e-12;

fn at(y: i32, m: u32, d: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, 0, 0, 0).unwrap()
}

fn open() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    (dir, store)
}

fn a() -> NewFeature<'static> {
    NewFeature {
        entity: "AAPL",
        name: "gpa",
        version: 1,
        period: "2022-09-30",
        value: 0.25,
        available_at: at(2022, 11, 1),
        computed_at: at(2022, 11, 2),
        inputs_sha256: "in1",
    }
}

fn rows(store: &Store) -> Vec<FeatureRow> {
    store.features_known("AAPL", "gpa", None).unwrap()
}

fn stats(inserted: usize, duplicates: usize) -> PutStats {
    PutStats {
        inserted,
        duplicates,
    }
}

fn close(x: f64, y: f64) -> bool {
    (x - y).abs() <= TOL
}

fn require_traits<T: std::fmt::Debug + Clone + PartialEq>() {}

// R-942 (1): a repeat inside one batch.
#[test]
fn repeat_in_one_batch_is_a_duplicate() {
    let (_d, store) = open();
    assert_eq!(store.put_features(&[a(), a()]).unwrap(), stats(1, 1));
    assert_eq!(rows(&store).len(), 1);
}

// R-942 (2): a stored key with another value and another available_at keeps the first row.
#[test]
fn stored_key_with_another_value_is_a_duplicate_and_keeps_the_first_row() {
    let (_d, store) = open();
    assert_eq!(store.put_features(&[a()]).unwrap(), stats(1, 0));
    let changed = NewFeature {
        value: 0.99,
        available_at: at(2023, 1, 5),
        ..a()
    };
    assert_eq!(store.put_features(&[changed]).unwrap(), stats(0, 1));
    let got = rows(&store);
    assert_eq!(got.len(), 1);
    assert!(close(got[0].value, 0.25));
    assert_eq!(got[0].available_at, at(2022, 11, 1));
}

// R-942 (3): in one batch the first row of a key wins over a later row of another value.
#[test]
fn first_row_of_a_key_in_a_batch_is_kept() {
    let (_d, store) = open();
    let a2 = NewFeature { value: 0.5, ..a() };
    let b = NewFeature {
        period: "2023-09-30",
        ..a()
    };
    assert_eq!(store.put_features(&[a(), a2, b]).unwrap(), stats(2, 1));
    let got = rows(&store);
    assert_eq!(got.len(), 2);
    let first = got.iter().find(|r| r.period == "2022-09-30").unwrap();
    assert!(close(first.value, 0.25));
}

// R-942 (4): a change in any one key field makes a new row.
#[test]
fn each_changed_key_field_is_a_new_row() {
    let (_d, store) = open();
    let batch = [
        a(),
        NewFeature {
            entity: "MSFT",
            ..a()
        },
        NewFeature {
            name: "sim_cosine",
            ..a()
        },
        NewFeature { version: 2, ..a() },
        NewFeature {
            period: "2021-09-30",
            ..a()
        },
        NewFeature {
            inputs_sha256: "in2",
            ..a()
        },
    ];
    assert_eq!(store.put_features(&batch).unwrap(), stats(6, 0));
    assert_eq!(rows(&store).len(), 4);
}

// R-942 (5): zero and negative values are stored, in insertion order.
#[test]
fn zero_and_negative_values_are_stored() {
    let (_d, store) = open();
    let zero = NewFeature { value: 0.0, ..a() };
    let negative = NewFeature {
        period: "2023-09-30",
        value: -1.5,
        ..a()
    };
    assert_eq!(store.put_features(&[zero, negative]).unwrap(), stats(2, 0));
    let got = rows(&store);
    assert_eq!(got.len(), 2);
    assert!(close(got[0].value, 0.0));
    assert!(close(got[1].value, -1.5));
}

// R-942 (6): a NaN in the first row refuses the whole batch.
#[test]
fn nan_in_the_first_row_refuses_the_batch_and_stores_nothing() {
    let (_d, store) = open();
    let nan = NewFeature {
        value: f64::NAN,
        ..a()
    };
    let err = store.put_features(&[nan, a()]).unwrap_err();
    assert!(matches!(err, StoreError::Invalid(_)));
    assert!(rows(&store).is_empty());
}

// R-942 (7): the row types are Debug + Clone + PartialEq.
#[test]
fn feature_types_are_debug_clone_partial_eq() {
    require_traits::<NewFeature<'static>>();
    require_traits::<FeatureRow>();
}
