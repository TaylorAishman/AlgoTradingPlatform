mod common;

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use common::d;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::{counting_session, decision_session, new_york_date, session_cut};

fn utc(y: i32, m: u32, day: u32, h: u32, mi: u32, s: u32) -> DateTime<Utc> {
    Utc.with_ymd_and_hms(y, m, day, h, mi, s).unwrap()
}

fn cal() -> TradingCalendar {
    TradingCalendar::new(vec![d(2024, 3, 1), d(2024, 3, 4), d(2024, 3, 5)]).unwrap()
}

// R-677
#[test]
fn session_cut_is_21z_in_standard_time() {
    assert_eq!(session_cut(d(2024, 3, 1)), Some(utc(2024, 3, 1, 21, 0, 0)));
}

// R-677
#[test]
fn session_cut_is_20z_in_summer_time() {
    assert_eq!(session_cut(d(2024, 7, 1)), Some(utc(2024, 7, 1, 20, 0, 0)));
}

// R-677, edge: DST start day
#[test]
fn session_cut_on_spring_forward_day_is_20z() {
    assert_eq!(
        session_cut(d(2024, 3, 10)),
        Some(utc(2024, 3, 10, 20, 0, 0))
    );
}

// R-677, edge: DST end day
#[test]
fn session_cut_on_fall_back_day_is_21z() {
    assert_eq!(
        session_cut(d(2024, 11, 3)),
        Some(utc(2024, 11, 3, 21, 0, 0))
    );
}

// R-677, edge: year 9999 returns a value or None
#[test]
fn session_cut_year_9999_is_none_or_21z() {
    let r = session_cut(NaiveDate::from_ymd_opt(9999, 12, 31).unwrap());
    assert!(r.is_none() || r == Some(utc(9999, 12, 31, 21, 0, 0)));
}

// R-677
#[test]
fn new_york_date_one_second_before_midnight_is_previous_day() {
    assert_eq!(new_york_date(utc(2024, 3, 1, 4, 59, 59)), d(2024, 2, 29));
}

// R-677
#[test]
fn new_york_date_at_local_midnight_is_the_day() {
    assert_eq!(new_york_date(utc(2024, 3, 1, 5, 0, 0)), d(2024, 3, 1));
}

// R-677, edge: DST offsets (summer midnight is 04:00Z)
#[test]
fn new_york_date_in_summer_uses_the_summer_offset() {
    assert_eq!(new_york_date(utc(2024, 7, 1, 3, 59, 59)), d(2024, 6, 30));
    assert_eq!(new_york_date(utc(2024, 7, 1, 4, 0, 0)), d(2024, 7, 1));
}

// R-678
#[test]
fn counting_session_one_second_before_cut_is_that_session() {
    assert_eq!(
        counting_session(&cal(), utc(2024, 3, 1, 20, 59, 59)),
        Some(d(2024, 3, 1))
    );
}

// R-678, edge: exactly at the cut moves to the next session
#[test]
fn counting_session_exactly_at_cut_is_next_session() {
    assert_eq!(
        counting_session(&cal(), utc(2024, 3, 1, 21, 0, 0)),
        Some(d(2024, 3, 4))
    );
}

// R-678
#[test]
fn counting_session_on_weekend_is_next_session() {
    assert_eq!(
        counting_session(&cal(), utc(2024, 3, 2, 12, 0, 0)),
        Some(d(2024, 3, 4))
    );
}

// R-678, edge: after the last cut
#[test]
fn counting_session_at_last_cut_is_none() {
    assert_eq!(counting_session(&cal(), utc(2024, 3, 5, 21, 0, 0)), None);
}

// R-679, edge: before the first cut
#[test]
fn decision_session_before_first_cut_is_none() {
    assert_eq!(decision_session(&cal(), utc(2024, 3, 1, 20, 59, 59)), None);
}

// R-679, edge: exactly at the cut counts
#[test]
fn decision_session_exactly_at_cut_is_that_session() {
    assert_eq!(
        decision_session(&cal(), utc(2024, 3, 1, 21, 0, 0)),
        Some(d(2024, 3, 1))
    );
}

// R-679
#[test]
fn decision_session_between_cuts_is_previous_session() {
    assert_eq!(
        decision_session(&cal(), utc(2024, 3, 4, 15, 0, 0)),
        Some(d(2024, 3, 1))
    );
}

// R-679, edge: after the last session returns it
#[test]
fn decision_session_after_last_session_is_the_last() {
    assert_eq!(
        decision_session(&cal(), utc(2024, 3, 6, 0, 0, 0)),
        Some(d(2024, 3, 5))
    );
}
