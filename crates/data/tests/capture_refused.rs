//! R-648: `capture` refuses an empty universe and a `today` with no date 30
//! days before it, before any request; the text of the error is not asserted.

mod capture_common;

use capture_common::{capture_mock, config, today, Scratch};
use chrono::{Days, NaiveDate};
use pt_alpaca::http::loopback_client;
use pt_config::config::Config;
use pt_data::capture::capture;
use pt_data::error::DataError;

/// Calls `capture` twice with `cfg` and `day` and asserts the same refusal,
/// no recorded request and no `out` both times.
fn assert_refused(name: &str, cfg: &Config, day: NaiveDate) {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    let scratch = Scratch::new(name);
    let out = scratch.path().join("out");
    for _ in 0..2 {
        let result = capture(&http, cfg, &out, &[], day);
        assert!(
            matches!(result, Err(DataError::Invalid(_))),
            "expected DataError::Invalid, got {result:?}"
        );
        assert_eq!(mock.requests().len(), 0);
        assert!(!out.exists());
    }
}

// R-648: the capture config after `universe.clear()`.
#[test]
fn an_empty_universe_is_refused_before_any_request_and_out_is_not_created() {
    let mut cfg = config();
    cfg.universe.clear();
    assert_refused("refused-empty", &cfg, today());
}

// R-648: `today == NaiveDate::MIN`.
#[test]
fn today_at_naive_date_min_is_refused_before_any_request_and_out_is_not_created() {
    assert_refused("refused-min", &config(), NaiveDate::MIN);
}

// R-648: `today` 29 days after `NaiveDate::MIN`.
#[test]
fn today_29_days_after_naive_date_min_is_refused_before_any_request_and_out_is_not_created() {
    let day = NaiveDate::MIN
        .checked_add_days(Days::new(29))
        .expect("date");
    assert_refused("refused-29", &config(), day);
}
