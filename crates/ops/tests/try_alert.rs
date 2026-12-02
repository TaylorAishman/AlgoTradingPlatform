//! Tests that `Alerter::try_alert` reports a failed store write (R-607).

use chrono::{TimeZone, Utc};
use pt_ops::alert::{Alerter, Level};
use pt_ops::error::OpsError;
use pt_store::db::Store;
use std::thread;
use std::time::Duration;

fn block_alerts(store: &Store) {
    store
        .execute_raw(
            "CREATE TRIGGER block_alerts BEFORE INSERT ON alerts \
             BEGIN SELECT RAISE(ABORT, 'blocked'); END",
        )
        .unwrap();
}

// R-607 (D-37; S1-R77): with blocked alerts and a webhook, `try_alert`
// returns Err(OpsError::Store(_)) after the listener got one POST.
#[test]
fn try_alert_reports_store_failure_after_posting() {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}/hook", server.server_addr().to_ip().unwrap());
    let handle = thread::spawn(move || {
        let req = server
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .expect("webhook should receive a POST");
        req.respond(tiny_http::Response::empty(200)).unwrap();
        // No second POST arrives.
        server
            .recv_timeout(Duration::from_millis(300))
            .unwrap()
            .is_none()
    });
    let store = Store::open_in_memory().unwrap();
    block_alerts(&store);
    let t = Utc.with_ymd_and_hms(2026, 3, 2, 14, 30, 0).unwrap();
    let alerter = Alerter::new(Some(url), vec![]);

    let result = alerter.try_alert(&store, Level::Warn, "x", "m", None, t);

    assert!(matches!(result, Err(OpsError::Store(_))), "{result:?}");
    assert!(handle.join().unwrap(), "exactly one POST expected");
}

// R-607: without a webhook on a normal store `try_alert` returns Ok(false)
// and the alert is stored.
#[test]
fn try_alert_without_webhook_returns_ok_false_and_stores() {
    let store = Store::open_in_memory().unwrap();
    let t = Utc.with_ymd_and_hms(2026, 3, 2, 14, 30, 0).unwrap();
    let alerter = Alerter::new(None, vec![]);

    let result = alerter.try_alert(&store, Level::Warn, "x", "m", None, t);

    assert_eq!(result, Ok(false));
    assert_eq!(
        store.alerts().unwrap(),
        vec![("warn".to_string(), "x".to_string(), "m".to_string(), false)]
    );
}

// R-607 edge row: empty code and message are stored as given.
#[test]
fn try_alert_stores_empty_code_and_message_as_given() {
    let store = Store::open_in_memory().unwrap();
    let t = Utc.with_ymd_and_hms(2026, 3, 2, 14, 30, 0).unwrap();
    let alerter = Alerter::new(None, vec![]);

    let result = alerter.try_alert(&store, Level::Info, "", "", None, t);

    assert_eq!(result, Ok(false));
    assert_eq!(
        store.alerts().unwrap(),
        vec![("info".to_string(), String::new(), String::new(), false)]
    );
}

// R-607 (old 352): `alert` with blocked alerts returns false, no panic.
#[test]
fn alert_with_blocked_alerts_returns_false_without_panic() {
    let store = Store::open_in_memory().unwrap();
    block_alerts(&store);
    let t = Utc.with_ymd_and_hms(2026, 3, 2, 14, 30, 0).unwrap();
    let alerter = Alerter::new(None, vec![]);

    let sent = alerter.alert(&store, Level::Warn, "x", "m", None, t);

    assert!(!sent);
    assert!(store.alerts().unwrap().is_empty());
}

// R-607 (old 353): a scrub string in the message is stored and posted as ***.
#[test]
fn try_alert_scrubs_stored_and_posted_message() {
    let server = tiny_http::Server::http("127.0.0.1:0").unwrap();
    let url = format!("http://{}/hook", server.server_addr().to_ip().unwrap());
    let handle = thread::spawn(move || {
        let mut req = server
            .recv_timeout(Duration::from_secs(10))
            .unwrap()
            .expect("webhook should receive a POST");
        let mut body = String::new();
        req.as_reader().read_to_string(&mut body).unwrap();
        req.respond(tiny_http::Response::empty(200)).unwrap();
        body
    });
    let store = Store::open_in_memory().unwrap();
    let t = Utc.with_ymd_and_hms(2026, 3, 2, 14, 30, 0).unwrap();
    let alerter = Alerter::new(Some(url), vec!["FAKEKEY123".to_string()]);

    let result = alerter.try_alert(&store, Level::Warn, "c", "key FAKEKEY123", None, t);
    let body = handle.join().unwrap();

    assert_eq!(result, Ok(true));
    let v: serde_json::Value = serde_json::from_str(&body).unwrap();
    assert_eq!(v["message"], "key ***");
    assert_eq!(store.alerts().unwrap()[0].2, "key ***");
}
