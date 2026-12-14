//! R-778 (D-165, D-293, D-294, Q-R32): `HttpTransport` takes one rate-limiter slot of the source
//! per request. One fake is clock and sleeper; its sleeper records the wait and advances the clock,
//! so no test sleeps. A wait is compared exactly.

use std::collections::BTreeMap;
use std::net::TcpListener;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pt_alpaca::limiter::{MonoClock, Sleeper};
use pt_config::secrets::Secret;
use pt_config::sources::{ForEach, Format, IngestCfg, RecordKind, SourceCfg, Transport};
use pt_sources::error::SourcesError;
use pt_sources::transport::{HttpTransport, Transport as _};

#[derive(Default)]
struct Fake {
    now: Mutex<Duration>,
    sleeps: Mutex<Vec<Duration>>,
}

impl Fake {
    fn advance(&self, by: Duration) {
        *self.now.lock().expect("now") += by;
    }
    fn waits(&self) -> Vec<Duration> {
        self.sleeps.lock().expect("sleeps").clone()
    }
}

impl MonoClock for Fake {
    fn now(&self) -> Duration {
        *self.now.lock().expect("now")
    }
}

impl Sleeper for Fake {
    fn sleep(&self, by: Duration) {
        self.sleeps.lock().expect("sleeps").push(by);
        self.advance(by);
    }
}

fn secs(n: u64) -> Duration {
    Duration::from_secs(n)
}

fn source(name: &str, limit: u32) -> SourceCfg {
    SourceCfg {
        name: name.to_string(),
        transport: Transport::Http,
        host: "api.example.invalid".to_string(),
        request: "/series".to_string(),
        for_each: ForEach::Once,
        of: String::new(),
        series: vec![],
        format: Format::JsonRows,
        record_kind: RecordKind::Observation,
        rows: String::new(),
        fields: BTreeMap::new(),
        min_interval_minutes: 60,
        max_requests_per_minute: limit,
        auth_header: String::new(),
        secret: String::new(),
        lookback_days: 7,
    }
}

/// A loopback server that answers every request with `status` and counts the requests.
fn serve(status: u16, served: Arc<AtomicUsize>) -> String {
    let server = tiny_http::Server::http("127.0.0.1:0").expect("bind loopback");
    let port = server.server_addr().to_ip().expect("ip address").port();
    std::thread::spawn(move || {
        server.incoming_requests().for_each(|req| {
            served.fetch_add(1, Ordering::SeqCst);
            let reply = tiny_http::Response::from_data(b"{}".to_vec()).with_status_code(status);
            req.respond(reply).expect("respond");
        });
    });
    format!("http://127.0.0.1:{port}")
}

fn cfg() -> IngestCfg {
    IngestCfg {
        enabled: true,
        user_agent: "pt-test-agent/1.0".to_string(),
        timeout_secs: 5,
        max_body_bytes: 1000,
        time_zone_default: "America/New_York".to_string(),
    }
}

fn build(
    secrets: BTreeMap<String, Secret>,
    urls: BTreeMap<String, String>,
) -> (HttpTransport, Arc<Fake>) {
    let fake = Arc::new(Fake::default());
    let clock: Arc<dyn MonoClock> = fake.clone();
    let sleeper: Arc<dyn Sleeper> = fake.clone();
    let transport =
        HttpTransport::with_clock(&cfg(), secrets, clock, sleeper, urls).expect("transport");
    (transport, fake)
}

/// One server answering `status` for each of `names`; returns its request counter too.
fn rig(names: &[&str], status: u16) -> (HttpTransport, Arc<Fake>, Arc<AtomicUsize>) {
    let served = Arc::new(AtomicUsize::new(0));
    let url = serve(status, Arc::clone(&served));
    let urls = names.iter().map(|n| (n.to_string(), url.clone())).collect();
    let (transport, fake) = build(BTreeMap::new(), urls);
    (transport, fake, served)
}

fn status(t: &HttpTransport, src: &SourceCfg) -> u16 {
    t.get(src, "/series").expect("fetched").status
}

// R-778 (1): limit 2, three requests at 0 s: all 200, three served, one wait of 60 s.
#[test]
fn third_request_at_one_instant_waits_sixty_seconds_once() {
    let (t, fake, served) = rig(&["fred"], 200);
    let fred = source("fred", 2);
    assert_eq!(
        [status(&t, &fred), status(&t, &fred), status(&t, &fred)],
        [200; 3]
    );
    assert_eq!(served.load(Ordering::SeqCst), 3);
    assert_eq!(fake.waits(), vec![secs(60)]);
}

// R-778 (2): requests at 0 s, 10 s and 25 s wait exactly 35 s once.
#[test]
fn requests_at_0_10_and_25_seconds_wait_thirty_five_seconds() {
    let (t, fake, _) = rig(&["fred"], 200);
    let fred = source("fred", 2);
    let first = status(&t, &fred);
    fake.advance(secs(10));
    let second = status(&t, &fred);
    fake.advance(secs(15));
    assert_eq!([first, second, status(&t, &fred)], [200; 3]);
    assert_eq!(fake.waits(), vec![secs(35)]);
}

// R-778 (3): three sources of limit 1, one request each: no wait.
#[test]
fn one_request_each_of_three_sources_records_no_wait() {
    let (t, fake, served) = rig(&["a", "b", "c"], 200);
    let got = ["a", "b", "c"].map(|n| status(&t, &source(n, 1)));
    assert_eq!(got, [200; 3]);
    assert_eq!(served.load(Ordering::SeqCst), 3);
    assert!(fake.waits().is_empty());
}

// R-778 (4): a full window of `fred` does not delay `bls`.
#[test]
fn a_full_window_of_one_source_does_not_delay_another() {
    let (t, fake, served) = rig(&["fred", "bls"], 200);
    let fred = source("fred", 2);
    let got = [
        status(&t, &fred),
        status(&t, &fred),
        status(&t, &source("bls", 1)),
    ];
    assert_eq!(got, [200; 3]);
    assert_eq!(served.load(Ordering::SeqCst), 3);
    assert!(fake.waits().is_empty());
}

// R-778 (5): a request refused with Path or Secret takes no slot.
#[test]
fn refused_requests_take_no_slot() {
    let (t, fake, served) = rig(&["fred"], 200);
    let fred = source("fred", 1);
    assert!(matches!(t.get(&fred, "series"), Err(SourcesError::Path(p)) if p == "series"));
    let keyed = SourceCfg {
        auth_header: "x-key".to_string(),
        secret: "fred".to_string(),
        ..source("fred", 1)
    };
    assert!(matches!(t.get(&keyed, "/series"), Err(SourcesError::Secret(k)) if k == "fred"));
    assert_eq!(status(&t, &fred), 200);
    assert!(fake.waits().is_empty());
    assert_eq!(served.load(Ordering::SeqCst), 1);
}

// R-778 (6): a sent request has taken a slot, a 404 reply or a transport error alike.
#[test]
fn a_reply_of_404_has_taken_a_slot() {
    let (t, fake, _) = rig(&["fred"], 404);
    let fred = source("fred", 1);
    assert_eq!([status(&t, &fred), status(&t, &fred)], [404; 2]);
    assert_eq!(fake.waits(), vec![secs(60)]);
}

#[test]
fn a_transport_error_has_taken_a_slot() {
    // The listener stays bound for the whole test, so no other server can take its port. It
    // closes each connection without a reply, so the transport sees a connection error.
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind");
    let port = listener.local_addr().expect("addr").port();
    std::thread::spawn(move || {
        for conn in listener.incoming() {
            drop(conn);
        }
    });
    let urls = BTreeMap::from([("fred".to_string(), format!("http://127.0.0.1:{port}"))]);
    let (t, fake) = build(BTreeMap::new(), urls);
    let fred = source("fred", 1);
    let got = [t.get(&fred, "/series"), t.get(&fred, "/series")];
    assert!(
        got.iter()
            .all(|r| matches!(r, Err(SourcesError::Transport(_)))),
        "{got:?}"
    );
    assert_eq!(fake.waits(), vec![secs(60)]);
}

// R-778 (7): the limit of the first `get` of a name stays.
#[test]
fn the_limit_of_the_first_request_of_a_source_stays() {
    let (t, fake, _) = rig(&["fred"], 200);
    let fred = source("fred", 2);
    let got = [
        status(&t, &fred),
        status(&t, &fred),
        status(&t, &source("fred", 5)),
    ];
    assert_eq!(got, [200; 3]);
    assert_eq!(fake.waits(), vec![secs(60)]);
}

// R-778 (8): limit 0 gives Transport, nothing sent, no wait; Path still wins.
#[test]
fn limit_zero_is_a_transport_error_and_sends_nothing() {
    let (t, fake, served) = rig(&["zero"], 200);
    let zero = source("zero", 0);
    assert!(matches!(
        t.get(&zero, "/series"),
        Err(SourcesError::Transport(_))
    ));
    assert!(matches!(t.get(&zero, "series"), Err(SourcesError::Path(p)) if p == "series"));
    assert_eq!(served.load(Ordering::SeqCst), 0);
    assert!(fake.waits().is_empty());
}

// R-778 (9): the Debug text is equal before and after requests and holds no key.
#[test]
fn debug_text_is_unchanged_by_requests_and_holds_no_key() {
    let served = Arc::new(AtomicUsize::new(0));
    let urls = BTreeMap::from([("fred".to_string(), serve(200, served))]);
    let keys = BTreeMap::from([(
        "fred".to_string(),
        Secret::new("FAKE-SOURCE-KEY".to_string()),
    )]);
    let (t, fake) = build(keys, urls);
    let before = format!("{t:?}");
    let fred = source("fred", 2);
    assert_eq!(
        [status(&t, &fred), status(&t, &fred), status(&t, &fred)],
        [200; 3]
    );
    assert_eq!(fake.waits(), vec![secs(60)]);
    assert_eq!(format!("{t:?}"), before);
    assert!(!before.contains("FAKE-SOURCE-KEY"), "{before}");
}

// R-778 (10): `new` and `with_base_urls` keep their signatures and return Ok.
#[test]
fn the_two_older_constructors_keep_their_signatures() {
    let sleeper = || -> Arc<dyn Sleeper> { Arc::new(Fake::default()) };
    assert!(HttpTransport::new(&cfg(), BTreeMap::new(), sleeper()).is_ok());
    let built = HttpTransport::with_base_urls(&cfg(), BTreeMap::new(), sleeper(), BTreeMap::new());
    assert!(built.is_ok());
}
