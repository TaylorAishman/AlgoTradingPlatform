//! Session cuts: the 16:00 New York close that splits one session's news from the next.

use chrono::{DateTime, NaiveDate, TimeZone, Utc};
use chrono_tz::America::New_York;

use crate::calendar::TradingCalendar;

/// 16:00 America/New_York on `date`, in UTC. None when the local time does not exist.
pub fn session_cut(date: NaiveDate) -> Option<DateTime<Utc>> {
    let local = date.and_hms_opt(16, 0, 0)?;
    let cut = New_York.from_local_datetime(&local).single()?;
    Some(cut.with_timezone(&Utc))
}

/// The first session s of `cal` with `available_at < session_cut(s)`.
pub fn counting_session(cal: &TradingCalendar, available_at: DateTime<Utc>) -> Option<NaiveDate> {
    // Sessions before the New York date of `available_at` have cuts before it.
    let day = new_york_date(available_at);
    let mut candidate = if cal.is_session(day) {
        Some(day)
    } else {
        cal.next_session(day)
    };
    while let Some(session) = candidate {
        if session_cut(session).is_some_and(|cut| available_at < cut) {
            return Some(session);
        }
        candidate = cal.next_session(session);
    }
    None
}

/// The last session s of `cal` with `session_cut(s) <= now`.
pub fn decision_session(cal: &TradingCalendar, now: DateTime<Utc>) -> Option<NaiveDate> {
    // Sessions after the New York date of `now` have cuts after it.
    let day = new_york_date(now);
    let mut candidate = if cal.is_session(day) {
        Some(day)
    } else {
        cal.prev_session(day)
    };
    while let Some(session) = candidate {
        if session_cut(session).is_some_and(|cut| cut <= now) {
            return Some(session);
        }
        candidate = cal.prev_session(session);
    }
    None
}

/// The America/New_York calendar date of `at`.
pub fn new_york_date(at: DateTime<Utc>) -> NaiveDate {
    at.with_timezone(&New_York).date_naive()
}
