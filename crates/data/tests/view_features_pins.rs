//! R-949: `StoreView::feature` serves the three feature names in every version, returns None for
//! another name, and returns the row stored last among rows of one `available_at`.
//! Digest items: G54 (features_known, put_features, NewFeature, FeatureName).

use chrono::{DateTime, TimeZone, Utc};
use pt_core::types::{PriceBasis, Symbol};
use pt_core::view::{FeatureName, HistoryView};
use pt_data::view::StoreView;
use pt_store::db::Store;
use pt_store::pit::NewFeature;

// R-949: "the value" is compared within 1e-9.
const TOL: f64 = 1e-9;

fn aapl() -> Symbol {
    Symbol::new("AAPL").unwrap()
}

fn name(s: &str) -> FeatureName {
    FeatureName::new(s).unwrap()
}

fn at(month: u32, d: u32, h: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2024, month, d, h, 0, 0).unwrap()
}

fn far() -> DateTime<Utc> {
    at(12, 31, 0)
}

fn put(store: &Store, nm: &str, version: u32, period: &str, value: f64, parts: (&str, u32, u32)) {
    let (hash, avail_day, computed_day) = parts;
    let row = NewFeature {
        entity: "AAPL",
        name: nm,
        version,
        period,
        value,
        available_at: at(1, avail_day, 10),
        computed_at: at(2, computed_day, 12),
        inputs_sha256: hash,
    };
    store.put_features(&[row]).unwrap();
}

fn load(store: &Store, asof: Option<DateTime<Utc>>) -> StoreView {
    StoreView::load(store, &[aapl()], "iex", PriceBasis::Adjusted, asof).unwrap()
}

fn value(view: &StoreView, nm: &str) -> f64 {
    view.feature(&aapl(), &name(nm), far()).unwrap().value
}

fn assert_value(view: &StoreView, nm: &str, want: f64) {
    let got = value(view, nm);
    assert!((got - want).abs() < TOL, "got {got}, want {want}");
}

// R-949 (1): of two rows at one available_at the one put last wins, in both put orders.
#[test]
fn tie_on_available_at_goes_to_the_row_put_last() {
    let asof = Some(at(3, 1, 12));
    let ab = Store::open_in_memory().unwrap();
    put(&ab, "gpa", 1, "2023-09-30", 0.2, ("h1", 2, 1));
    put(&ab, "gpa", 1, "2023-09-30", 0.3, ("h2", 2, 1));
    assert_value(&load(&ab, None), "gpa", 0.3);
    assert_value(&load(&ab, asof), "gpa", 0.3);
    let ba = Store::open_in_memory().unwrap();
    put(&ba, "gpa", 1, "2023-09-30", 0.3, ("h2", 2, 1));
    put(&ba, "gpa", 1, "2023-09-30", 0.2, ("h1", 2, 1));
    assert_value(&load(&ba, None), "gpa", 0.2);
    assert_value(&load(&ba, asof), "gpa", 0.2);
}

// R-949 (2): the tie does not read computed_at.
#[test]
fn tie_does_not_read_computed_at() {
    let store = Store::open_in_memory().unwrap();
    put(&store, "gpa", 1, "2023-09-30", 0.2, ("h1", 2, 2));
    put(&store, "gpa", 1, "2023-09-30", 0.3, ("h2", 2, 1));
    assert_value(&load(&store, None), "gpa", 0.3);
    assert_value(&load(&store, Some(at(2, 2, 12))), "gpa", 0.3);
    assert_value(&load(&store, Some(at(2, 1, 12))), "gpa", 0.3);
}

// R-949 (3): the version is not read; equal available_at goes to the row put last.
#[test]
fn versions_at_one_available_at_go_to_the_row_put_last() {
    let store = Store::open_in_memory().unwrap();
    put(&store, "gpa", 2, "2023-09-30", 0.5, ("h1", 2, 1));
    put(&store, "gpa", 1, "2023-09-30", 0.6, ("h1", 2, 1));
    assert_value(&load(&store, None), "gpa", 0.6);
}

// R-949 (3) edge: strict `before` between two versions of different available_at.
#[test]
fn versions_at_different_available_at_follow_the_instant_strictly() {
    let store = Store::open_in_memory().unwrap();
    put(&store, "gpa", 2, "2023-09-30", 0.5, ("h1", 2, 1));
    put(&store, "gpa", 1, "2023-09-30", 0.6, ("h1", 3, 1));
    let view = load(&store, None);
    assert_value(&view, "gpa", 0.6);
    let cut = view.feature(&aapl(), &name("gpa"), at(1, 3, 10)).unwrap();
    assert!((cut.value - 0.5).abs() < TOL, "got {}", cut.value);
}

// R-949 (4): sim_cosine and sestm_score are served with period and available_at.
#[test]
fn the_other_two_names_are_served_with_period_and_available_at() {
    let store = Store::open_in_memory().unwrap();
    put(&store, "sim_cosine", 1, "2023-12-31", 0.9, ("h1", 2, 1));
    put(&store, "sestm_score", 1, "2024-01-02", 0.7, ("h1", 2, 1));
    for asof in [None, Some(at(3, 1, 12))] {
        let view = load(&store, asof);
        for (nm, want, period) in [
            ("sim_cosine", 0.9, "2023-12-31"),
            ("sestm_score", 0.7, "2024-01-02"),
        ] {
            let p = view.feature(&aapl(), &name(nm), far()).unwrap();
            assert!((p.value - want).abs() < TOL, "{nm}: got {}", p.value);
            assert_eq!(p.period, period);
            assert_eq!(p.available_at, at(1, 2, 10));
        }
    }
}

// R-949 (5): a fourth name is stored but never served.
#[test]
fn a_fourth_name_is_stored_but_not_served() {
    let store = Store::open_in_memory().unwrap();
    put(&store, "novelty", 1, "2023-09-30", 0.4, ("h1", 2, 1));
    assert_eq!(
        store.features_known("AAPL", "novelty", None).unwrap().len(),
        1
    );
    for asof in [None, Some(at(3, 1, 12))] {
        assert!(load(&store, asof)
            .feature(&aapl(), &name("novelty"), far())
            .is_none());
    }
}
