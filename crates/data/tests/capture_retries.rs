//! R-637: `capture` adds no retry of its own; only the client's own retry shows.

mod capture_common;

use capture_common::{capture_mock, config, today, Scratch};
use pt_alpaca::http::loopback_client;
use pt_data::capture::capture;

fn count(mock: &pt_mock_alpaca::server::MockAlpaca, path: &str) -> usize {
    mock.requests().iter().filter(|r| r.path == path).count()
}

// R-637: five 500 replies on the clock: five clock requests, fifteen in all.
#[test]
fn five_500_replies_on_the_clock_give_five_clock_requests_and_fifteen_in_all() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    mock.reject_next("GET", "/v2/clock", 5, 500);
    let dir = Scratch::new("retries-five");
    capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    assert_eq!(count(&mock, "/v2/clock"), 5);
    assert_eq!(mock.requests().len(), 15);
}

// R-637: four 500 replies on the clock: the fifth request succeeds.
#[test]
fn four_500_replies_on_the_clock_end_in_status_200_after_five_clock_requests() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    mock.reject_next("GET", "/v2/clock", 4, 500);
    let dir = Scratch::new("retries-four");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    let e = entries
        .iter()
        .find(|e| e.file == "clock.json")
        .expect("entry");
    assert_eq!(e.status, 200);
    assert_eq!(count(&mock, "/v2/clock"), 5);
}

// R-637: a 404 is sent once.
#[test]
fn a_404_on_positions_is_sent_once_and_recorded_with_eleven_requests_in_all() {
    let mock = capture_mock("SPY");
    let http = loopback_client(&mock.url()).expect("loopback");
    mock.reject_next("GET", "/v2/positions", 1, 404);
    let dir = Scratch::new("retries-404");
    let entries = capture(&http, &config(), dir.path(), &[], today()).expect("capture is Ok");
    let e = entries
        .iter()
        .find(|e| e.file == "positions.json")
        .expect("entry");
    assert_eq!(e.status, 404);
    assert_eq!(count(&mock, "/v2/positions"), 1);
    assert_eq!(mock.requests().len(), 11);
}
