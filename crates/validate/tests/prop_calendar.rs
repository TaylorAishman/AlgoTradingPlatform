//! Properties of the trading calendar and the monthly schedule (R-612), through
//! `common::prop::runner()`.

mod common;

use chrono::{Datelike, NaiveDate};
use proptest::prelude::*;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::schedule::monthly_schedule;

/// A strictly ascending list of 2 to 400 dates: a start day and gaps of 1 to 45 days.
fn session_lists() -> impl Strategy<Value = Vec<NaiveDate>> {
    (0i64..3000, prop::collection::vec(1i64..=45, 1..=399)).prop_map(|(start, gaps)| {
        let mut day =
            NaiveDate::from_ymd_opt(2010, 1, 1).unwrap() + chrono::Days::new(start as u64);
        let mut dates = vec![day];
        for gap in gaps {
            day += chrono::Duration::days(gap);
            dates.push(day);
        }
        dates
    })
}

fn month(d: NaiveDate) -> (i32, u32) {
    (d.year(), d.month())
}

// R-612: prev_session(next_session(s)) == s for every session with a successor.
#[test]
fn prev_session_of_next_session_is_the_session() {
    common::prop::runner()
        .run(&session_lists(), |dates| {
            let cal = TradingCalendar::new(dates.clone()).unwrap();
            for &s in &dates {
                if let Some(next) = cal.next_session(s) {
                    prop_assert_eq!(cal.prev_session(next), Some(s));
                }
            }
            Ok(())
        })
        .unwrap();
}

// R-612: every rebalance trades on the session after its signal date, in another month.
#[test]
fn every_rebalance_trades_on_the_next_session_in_another_month() {
    common::prop::runner()
        .run(&session_lists(), |dates| {
            let cal = TradingCalendar::new(dates.clone()).unwrap();
            let schedule = monthly_schedule(&cal, dates[0], *dates.last().unwrap());
            for r in &schedule {
                prop_assert_eq!(cal.next_session(r.signal_date), Some(r.trade_date));
                prop_assert_ne!(month(r.signal_date), month(r.trade_date));
            }
            Ok(())
        })
        .unwrap();
}

// R-612: signal dates are strictly ascending and no month has two.
#[test]
fn signal_dates_ascend_and_no_month_has_two() {
    common::prop::runner()
        .run(&session_lists(), |dates| {
            let cal = TradingCalendar::new(dates.clone()).unwrap();
            let schedule = monthly_schedule(&cal, dates[0], *dates.last().unwrap());
            for pair in schedule.windows(2) {
                prop_assert!(pair[0].signal_date < pair[1].signal_date);
                prop_assert_ne!(month(pair[0].signal_date), month(pair[1].signal_date));
            }
            Ok(())
        })
        .unwrap();
}
