//! Pure extraction of records from fetched bodies, instant parsing and body shapes.

use chrono::{DateTime, Duration, NaiveDate, NaiveDateTime, NaiveTime, TimeZone, Utc};
use chrono_tz::America::New_York;

/// Reads a timestamp as UTC, late rather than early (D-132).
///
/// An RFC 3339 value with an offset is converted to UTC. A date-time without a
/// zone, with `T` or a space between date and time, is New York local time. A
/// date alone is 23:59:59 New York time on that day. Anything else is `None`.
/// A local time repeated by the autumn clock change reads as the later of its
/// two instants; a local time skipped by the spring change reads as one hour
/// later, after the gap.
pub fn parse_instant(text: &str) -> Option<DateTime<Utc>> {
    if let Ok(instant) = DateTime::parse_from_rfc3339(text) {
        return Some(instant.with_timezone(&Utc));
    }
    if let Ok(local) = NaiveDateTime::parse_from_str(text, "%Y-%m-%dT%H:%M:%S%.f") {
        return new_york_late(local);
    }
    if let Ok(local) = NaiveDateTime::parse_from_str(text, "%Y-%m-%d %H:%M:%S%.f") {
        return new_york_late(local);
    }
    if let Ok(date) = NaiveDate::parse_from_str(text, "%Y-%m-%d") {
        let end_of_day = NaiveTime::from_hms_opt(23, 59, 59)?;
        return new_york_late(date.and_time(end_of_day));
    }
    None
}

/// The latest UTC instant of a New York local time; a skipped local time is
/// moved one hour forward, past the gap.
fn new_york_late(local: NaiveDateTime) -> Option<DateTime<Utc>> {
    let instant = match New_York.from_local_datetime(&local).latest() {
        Some(instant) => instant,
        None => New_York
            .from_local_datetime(&local.checked_add_signed(Duration::hours(1))?)
            .latest()?,
    };
    Some(instant.with_timezone(&Utc))
}
