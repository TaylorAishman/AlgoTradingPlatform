//! The scripted mock model server.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::thread::JoinHandle;
use std::time::Duration;

/// Message content of the reply served when no reply is queued.
const DEFAULT_CONTENT: &str = r#"{"allocation":{},"cash":"1"}"#;

#[derive(Default)]
struct State {
    /// Replies queued by `reply_next`, served before the script.
    replies: VecDeque<(u16, String)>,
    /// Bodies queued by `script`, served with status 200.
    script: VecDeque<String>,
    /// Delay of the next reply in milliseconds.
    stall: Option<u64>,
    /// Every request body received, oldest first.
    requests: Vec<String>,
}

/// A mock of the model endpoint bound to 127.0.0.1 on a free port.
pub struct MockModel {
    server: Arc<tiny_http::Server>,
    state: Arc<Mutex<State>>,
    port: u16,
    worker: Option<JoinHandle<()>>,
}

/// The 200 body of section 6.7 whose message content is `DEFAULT_CONTENT`.
fn default_reply() -> String {
    serde_json::json!({
        "choices": [{"message": {"role": "assistant", "content": DEFAULT_CONTENT}}],
        "usage": {"prompt_tokens": 0, "completion_tokens": 0}
    })
    .to_string()
}

fn respond(request: tiny_http::Request, status: u16, body: String) {
    let mut response = tiny_http::Response::from_string(body).with_status_code(status);
    if let Ok(h) = tiny_http::Header::from_bytes("Content-Type", "application/json") {
        response.add_header(h);
    }
    // An error here means the client has gone, for example after its own
    // timeout; the mock has nobody left to tell, so the error is dropped.
    let _ = request.respond(response);
}

impl MockModel {
    /// Bind 127.0.0.1 on a free port and start serving.
    pub fn start() -> MockModel {
        let server = Arc::new(tiny_http::Server::http("127.0.0.1:0").expect("bind loopback port"));
        let port = server
            .server_addr()
            .to_ip()
            .expect("server listens on an IP address")
            .port();
        let state = Arc::new(Mutex::new(State::default()));
        let worker = {
            let server = Arc::clone(&server);
            let state = Arc::clone(&state);
            std::thread::spawn(move || {
                for mut request in server.incoming_requests() {
                    let mut bytes = Vec::new();
                    // A failed read keeps the bytes read so far; the request is
                    // still recorded and answered, which is what a test inspects.
                    let _ = request.as_reader().read_to_end(&mut bytes);
                    let body = String::from_utf8_lossy(&bytes).into_owned();
                    let mut st = state.lock().unwrap_or_else(|e| e.into_inner());
                    st.requests.push(body);
                    // The stall applies to the next reply of any kind, so it is
                    // taken before the method is checked (R-845).
                    let stall = st.stall.take();
                    let (status, text) = if *request.method() != tiny_http::Method::Post {
                        (405, String::new())
                    } else if let Some(reply) = st.replies.pop_front() {
                        reply
                    } else if let Some(scripted) = st.script.pop_front() {
                        (200, scripted)
                    } else {
                        (200, default_reply())
                    };
                    drop(st);
                    match stall {
                        // A stalled reply is sent from its own thread, so the
                        // worker keeps serving and `Drop` does not wait for it.
                        Some(millis) => {
                            std::thread::spawn(move || {
                                std::thread::sleep(Duration::from_millis(millis));
                                respond(request, status, text);
                            });
                        }
                        None => respond(request, status, text),
                    }
                }
            })
        };
        MockModel {
            server,
            state,
            port,
            worker: Some(worker),
        }
    }

    /// Base URL of the server, `http://127.0.0.1:<port>`.
    pub fn url(&self) -> String {
        format!("http://127.0.0.1:{}", self.port)
    }

    /// Queue `bodies`, each answered with status 200 to one `POST`, in order.
    pub fn script(&self, bodies: &[&str]) {
        let mut st = self.state.lock().unwrap_or_else(|e| e.into_inner());
        st.script.extend(bodies.iter().map(|b| b.to_string()));
    }

    /// Answer the next `POST` with `status` and `body`, before the script.
    pub fn reply_next(&self, status: u16, body: &str) {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .replies
            .push_back((status, body.to_string()));
    }

    /// Delay the next reply by `millis` milliseconds; later replies are not delayed.
    pub fn stall_next(&self, millis: u64) {
        self.state.lock().unwrap_or_else(|e| e.into_inner()).stall = Some(millis);
    }

    /// Every request body received so far, oldest first.
    pub fn requests(&self) -> Vec<String> {
        self.state
            .lock()
            .unwrap_or_else(|e| e.into_inner())
            .requests
            .clone()
    }
}

// `tiny_http::Server` has no `Debug`, so the impl shows the port only.
impl std::fmt::Debug for MockModel {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("MockModel")
            .field("port", &self.port)
            .finish_non_exhaustive()
    }
}

impl Drop for MockModel {
    fn drop(&mut self) {
        self.server.unblock();
        if let Some(w) = self.worker.take() {
            // Err only if the worker panicked; panicking again inside `drop`
            // could abort the test process, so the error is dropped.
            let _ = w.join();
        }
    }
}
