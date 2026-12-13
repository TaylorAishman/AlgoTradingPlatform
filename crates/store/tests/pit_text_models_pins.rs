//! R-944: `text_model_before` returns, among the models of one `fitted_through`, the highest
//! version known at `known_by`, and prefers a greater `fitted_through` to a higher version.
//! Test-only: every case passes on the code of D59.
//! Cards: research-text-signals S167-X06 (look-ahead rule; no formula or constant applies);
//! decision D-236.

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{NewTextModel, TextModelRow};

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn at(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, h, mi, s).unwrap()
}

fn put(
    store: &Store,
    version: u32,
    fitted_through: NaiveDate,
    created_at: DateTime<Utc>,
    body: &str,
) {
    put_full(store, version, fitted_through, created_at, body, "{}", 10);
}

fn put_full(
    store: &Store,
    version: u32,
    fitted_through: NaiveDate,
    created_at: DateTime<Utc>,
    body: &str,
    params: &str,
    n_articles: u32,
) {
    let stored = store
        .put_text_model(&NewTextModel {
            name: "sestm",
            version,
            fitted_through,
            params_json: params,
            body_json: body,
            n_articles,
            created_at,
        })
        .unwrap();
    assert!(stored);
}

fn body_of(row: Option<TextModelRow>) -> Option<String> {
    row.map(|r| r.body_json)
}

fn get(store: &Store, session: NaiveDate, known_by: Option<DateTime<Utc>>) -> Option<TextModelRow> {
    store.text_model_before("sestm", session, known_by).unwrap()
}

#[test]
fn highest_version_of_one_fitted_through_known_at_known_by_is_returned() {
    let store = Store::open_in_memory().unwrap();
    put(&store, 2, day(2024, 2, 29), at(2024, 3, 2, 6, 0, 0), "v2");
    put(&store, 1, day(2024, 2, 29), at(2024, 3, 1, 6, 0, 0), "v1");
    let s = day(2024, 3, 4);
    assert_eq!(body_of(get(&store, s, None)).as_deref(), Some("v2"));
    let before_v2 = Some(at(2024, 3, 2, 5, 59, 59));
    assert_eq!(body_of(get(&store, s, before_v2)).as_deref(), Some("v1"));
    let at_v2 = Some(at(2024, 3, 2, 6, 0, 0));
    assert_eq!(body_of(get(&store, s, at_v2)).as_deref(), Some("v2"));
    let before_all = Some(at(2024, 3, 1, 5, 59, 59));
    assert_eq!(body_of(get(&store, s, before_all)), None);
}

#[test]
fn greater_fitted_through_beats_a_higher_version() {
    let store = Store::open_in_memory().unwrap();
    put(
        &store,
        2,
        day(2024, 1, 31),
        at(2024, 2, 1, 6, 0, 0),
        "jan-v2",
    );
    put(
        &store,
        1,
        day(2024, 2, 29),
        at(2024, 3, 1, 6, 0, 0),
        "feb-v1",
    );
    assert_eq!(
        body_of(get(&store, day(2024, 3, 4), None)).as_deref(),
        Some("feb-v1")
    );
    assert_eq!(
        body_of(get(&store, day(2024, 2, 29), None)).as_deref(),
        Some("jan-v2")
    );
}

#[test]
fn known_by_is_compared_to_the_half_second() {
    let store = Store::open_in_memory().unwrap();
    let created = at(2024, 3, 1, 6, 0, 0) + chrono::Duration::milliseconds(500);
    put(&store, 1, day(2024, 2, 29), created, "half");
    let s = day(2024, 3, 4);
    assert_eq!(body_of(get(&store, s, Some(at(2024, 3, 1, 6, 0, 0)))), None);
    let row = get(&store, s, Some(created)).unwrap();
    assert_eq!(row.body_json, "half");
    assert_eq!(row.created_at, created);
}

#[test]
fn empty_body_bad_params_zero_and_max_articles_are_stored_as_given() {
    let store = Store::open_in_memory().unwrap();
    put_full(
        &store,
        1,
        day(2024, 2, 29),
        at(2024, 3, 1, 6, 0, 0),
        "",
        "not json",
        0,
    );
    put_full(
        &store,
        2,
        day(2024, 2, 29),
        at(2024, 3, 2, 6, 0, 0),
        "v2",
        "{}",
        4_294_967_295,
    );
    let s = day(2024, 3, 4);
    let latest = get(&store, s, None).unwrap();
    assert_eq!(latest.version, 2);
    assert_eq!(latest.n_articles, 4_294_967_295);
    let first = get(&store, s, Some(at(2024, 3, 1, 12, 0, 0))).unwrap();
    assert_eq!(first.version, 1);
    assert_eq!(first.params_json, "not json");
    assert_eq!(first.body_json, "");
    assert_eq!(first.n_articles, 0);
}

#[test]
fn model_types_are_debug_clone_eq() {
    fn needs<T: std::fmt::Debug + Clone + PartialEq + Eq>() {}
    needs::<NewTextModel<'static>>();
    needs::<TextModelRow>();
}
