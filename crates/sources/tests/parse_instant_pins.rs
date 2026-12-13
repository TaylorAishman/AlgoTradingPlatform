//! R-947 (D-243, S65-X03): `parse_instant` at a clock change, with a fraction of a second,
//! and without seconds.

use pt_sources::extract::parse_instant;

fn check(cases: &[(&str, Option<&str>)]) {
    for (text, want) in cases {
        let got = parse_instant(text).map(|t| t.to_rfc3339());
        assert_eq!(got.as_deref(), *want, "input {text}");
    }
}

#[test]
fn autumn_repeated_local_time_takes_the_later_instant_and_an_offset_rules() {
    check(&[
        ("2024-11-03T01:30:00", Some("2024-11-03T06:30:00+00:00")),
        ("2024-11-03T00:59:59", Some("2024-11-03T04:59:59+00:00")),
        ("2024-11-03T02:00:00", Some("2024-11-03T07:00:00+00:00")),
        (
            "2024-11-03T01:30:00-04:00",
            Some("2024-11-03T05:30:00+00:00"),
        ),
    ]);
}

#[test]
fn spring_skipped_local_time_moves_forward_one_hour() {
    check(&[
        ("2024-03-10T02:30:00", Some("2024-03-10T07:30:00+00:00")),
        ("2024-03-10T01:59:59", Some("2024-03-10T06:59:59+00:00")),
        ("2024-03-10T03:00:00", Some("2024-03-10T07:00:00+00:00")),
    ]);
}

#[test]
fn date_alone_on_a_change_day_is_the_end_of_that_day() {
    check(&[
        ("2024-03-10", Some("2024-03-11T03:59:59+00:00")),
        ("2024-11-03", Some("2024-11-04T04:59:59+00:00")),
    ]);
}

#[test]
fn fraction_of_a_second_is_kept_in_both_forms() {
    check(&[
        (
            "2024-03-01T10:00:00.5",
            Some("2024-03-01T15:00:00.500+00:00"),
        ),
        (
            "2024-03-01 10:00:00.25",
            Some("2024-03-01T15:00:00.250+00:00"),
        ),
    ]);
}

#[test]
fn zone_less_value_without_seconds_is_no_instant() {
    check(&[("2024-03-01T10:00", None), ("2024-03-01 10:00", None)]);
}
