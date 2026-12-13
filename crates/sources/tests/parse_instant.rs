//! R-771 (D-132, S65-X03): `parse_instant` reads a timestamp late, never early.

use pt_sources::extract::parse_instant;

fn utc(text: &str) -> Option<String> {
    parse_instant(text).map(|t| t.to_rfc3339())
}

fn some(text: &str) -> Option<String> {
    Some(text.to_string())
}

#[test]
fn rfc3339_with_offset_is_converted_to_utc() {
    assert_eq!(
        utc("2024-03-01T10:00:00-05:00"),
        some("2024-03-01T15:00:00+00:00")
    );
}

#[test]
fn rfc3339_with_z_is_kept() {
    assert_eq!(
        utc("2024-03-01T15:00:00Z"),
        some("2024-03-01T15:00:00+00:00")
    );
}

#[test]
fn zone_less_date_time_with_t_is_new_york_standard_time() {
    assert_eq!(
        utc("2024-03-01T10:00:00"),
        some("2024-03-01T15:00:00+00:00")
    );
}

#[test]
fn zone_less_date_time_with_space_is_new_york_standard_time() {
    assert_eq!(
        utc("2024-03-01 10:00:00"),
        some("2024-03-01T15:00:00+00:00")
    );
}

#[test]
fn zone_less_date_time_in_summer_uses_the_daylight_offset() {
    assert_eq!(
        utc("2024-07-01T10:00:00"),
        some("2024-07-01T14:00:00+00:00")
    );
}

#[test]
fn date_alone_is_the_end_of_that_day_in_new_york() {
    assert_eq!(utc("2024-03-01"), some("2024-03-02T04:59:59+00:00"));
}

#[test]
fn date_alone_in_summer_is_the_end_of_that_day_in_daylight_time() {
    assert_eq!(utc("2024-07-01"), some("2024-07-02T03:59:59+00:00"));
}

#[test]
fn compact_date_is_no_instant() {
    assert_eq!(utc("20240301"), None);
}

#[test]
fn free_text_is_no_instant() {
    assert_eq!(utc("yesterday"), None);
}

#[test]
fn empty_string_is_no_instant() {
    assert_eq!(utc(""), None);
}
