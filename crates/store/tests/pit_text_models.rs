//! R-720: `text_model_before` returns the model with the greatest `fitted_through` strictly
//! before the session among those created at or before `known_by`; a second `put_text_model`
//! of the same name, version and `fitted_through` returns false.
//! Cards: research-text-signals S167-X06 (look-ahead rule; no formula or constant applies);
//! decision D-151.
//! Assumed shapes (architecture 6.3 names `NewTextModel` and `TextModelRow` and gives only the
//! columns of `text_models`): `NewTextModel<'a>` holds one field per column but `id`:
//! `name: &'a str`, `version: u32`, `fitted_through: NaiveDate`, `params_json: &'a str`,
//! `body_json: &'a str`, `n_articles: u32`, `created_at: DateTime<Utc>`; `TextModelRow` holds
//! the same fields owning its texts, with `id: i64` first; both in `pt_store::pit`.

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use pt_store::db::Store;
use pt_store::pit::{NewTextModel, TextModelRow};
use tempfile::TempDir;

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).unwrap()
}

fn at(y: i32, m: u32, d: u32, h: u32, mi: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, d, h, mi, s).unwrap()
}

fn open() -> (TempDir, Store) {
    let dir = TempDir::new().unwrap();
    let store = Store::open(&dir.path().join("pit.db")).unwrap();
    (dir, store)
}

fn model<'a>(
    name: &'a str,
    fitted_through: NaiveDate,
    body: &'a str,
    n_articles: u32,
    created_at: DateTime<Utc>,
) -> NewTextModel<'a> {
    NewTextModel {
        name,
        version: 1,
        fitted_through,
        params_json: "{\"kappa\":0.1}",
        body_json: body,
        n_articles,
        created_at,
    }
}

fn jan_created() -> DateTime<Utc> {
    at(2024, 2, 1, 6, 0, 0)
}

fn feb_created() -> DateTime<Utc> {
    at(2024, 3, 1, 6, 0, 5)
}

fn jan() -> NewTextModel<'static> {
    model(
        "sestm",
        day(2024, 1, 31),
        "{\"m\":\"jan\"}",
        12,
        jan_created(),
    )
}

fn feb() -> NewTextModel<'static> {
    model(
        "sestm",
        day(2024, 2, 29),
        "{\"m\":\"feb\"}",
        15,
        feb_created(),
    )
}

fn two_models() -> (TempDir, Store) {
    let (d, store) = open();
    assert!(store.put_text_model(&jan()).unwrap());
    assert!(store.put_text_model(&feb()).unwrap());
    (d, store)
}

fn body_of(row: Option<TextModelRow>) -> Option<String> {
    row.map(|r| r.body_json)
}

#[test]
fn session_equal_to_fitted_through_gives_the_earlier_model() {
    let (_d, store) = two_models();
    let got = store
        .text_model_before("sestm", day(2024, 2, 29), None)
        .unwrap();
    assert_eq!(body_of(got), Some("{\"m\":\"jan\"}".to_string()));
}

#[test]
fn session_after_the_later_fit_gives_the_later_model_with_every_field() {
    let (_d, store) = two_models();
    let got = store
        .text_model_before("sestm", day(2024, 3, 1), None)
        .unwrap()
        .unwrap();
    assert_eq!(got.name, "sestm");
    assert_eq!(got.version, 1);
    assert_eq!(got.fitted_through, day(2024, 2, 29));
    assert_eq!(got.params_json, "{\"kappa\":0.1}");
    assert_eq!(got.body_json, "{\"m\":\"feb\"}");
    assert_eq!(got.n_articles, 15);
    assert_eq!(got.created_at, feb_created());
}

#[test]
fn known_by_one_second_before_the_later_created_at_gives_the_earlier_model() {
    let (_d, store) = two_models();
    let known = at(2024, 3, 1, 6, 0, 4);
    let got = store
        .text_model_before("sestm", day(2024, 3, 1), Some(known))
        .unwrap();
    assert_eq!(body_of(got), Some("{\"m\":\"jan\"}".to_string()));
}

#[test]
fn known_by_equal_to_created_at_includes_the_model() {
    let (_d, store) = two_models();
    let got = store
        .text_model_before("sestm", day(2024, 3, 1), Some(feb_created()))
        .unwrap();
    assert_eq!(body_of(got), Some("{\"m\":\"feb\"}".to_string()));
}

#[test]
fn session_on_the_first_fitted_through_gives_none() {
    let (_d, store) = two_models();
    let got = store
        .text_model_before("sestm", day(2024, 1, 31), None)
        .unwrap();
    assert_eq!(body_of(got), None);
}

#[test]
fn known_by_before_every_created_at_gives_none() {
    let (_d, store) = two_models();
    let known = at(2024, 2, 1, 5, 59, 59);
    let got = store
        .text_model_before("sestm", day(2024, 3, 1), Some(known))
        .unwrap();
    assert_eq!(body_of(got), None);
}

#[test]
fn empty_store_gives_none() {
    let (_d, store) = open();
    let got = store
        .text_model_before("sestm", day(2024, 3, 1), None)
        .unwrap();
    assert_eq!(body_of(got), None);
}

#[test]
fn another_name_is_not_returned() {
    let (_d, store) = two_models();
    let got = store
        .text_model_before("other", day(2024, 3, 1), None)
        .unwrap();
    assert_eq!(body_of(got), None);
}

#[test]
fn second_put_of_the_same_name_version_and_fitted_through_returns_false_and_keeps_the_first() {
    let (_d, store) = open();
    assert!(store.put_text_model(&jan()).unwrap());
    let again = model(
        "sestm",
        day(2024, 1, 31),
        "{\"m\":\"changed\"}",
        99,
        at(2024, 2, 2, 0, 0, 0),
    );
    assert!(!store.put_text_model(&again).unwrap());
    let got = store
        .text_model_before("sestm", day(2024, 2, 1), None)
        .unwrap()
        .unwrap();
    assert_eq!(got.body_json, "{\"m\":\"jan\"}");
    assert_eq!(got.n_articles, 12);
    assert_eq!(got.created_at, jan_created());
}

#[test]
fn a_model_of_another_name_with_the_same_fitted_through_is_stored() {
    let (_d, store) = open();
    assert!(store.put_text_model(&jan()).unwrap());
    let other = model("other", day(2024, 1, 31), "{}", 0, jan_created());
    assert!(store.put_text_model(&other).unwrap());
    let got = store
        .text_model_before("other", day(2024, 2, 1), None)
        .unwrap()
        .unwrap();
    assert_eq!(got.body_json, "{}");
    assert_eq!(got.n_articles, 0);
}
