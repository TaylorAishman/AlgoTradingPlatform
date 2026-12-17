//! R-1078 (D-370; `decisions.md` "Revision 26" A9): the failure texts of `trader agent doctor`,
//! one line each, exit 1, standard error empty, pinned as built by R92.

mod common;

use common::agent::{setup, AgentEnv};
use common::{stderr, stdout};

/// A 200 body whose message is a call `id` of the tool `name`, with no content.
fn tool_reply(id: &str, name: &str) -> String {
    format!(
        r#"{{"choices":[{{"message":{{"role":"assistant","content":null,"tool_calls":[{{"id":"{id}","type":"function","function":{{"name":"{name}","arguments":"{{}}"}}}}]}}}}],"usage":{{"prompt_tokens":1,"completion_tokens":1}}}}"#
    )
}

/// A 200 body whose message is the text `content` and holds no call.
fn final_reply(content: &str) -> String {
    format!(
        r#"{{"choices":[{{"message":{{"role":"assistant","content":"{content}"}}}}],"usage":{{"prompt_tokens":1,"completion_tokens":1}}}}"#
    )
}

/// Run `trader agent doctor` and assert the exit code, the one line of standard output and the
/// empty standard error.
fn assert_doctor(e: &AgentEnv, code: i32, text: &str) {
    let out = e.trader(&["agent", "doctor"]);
    assert_eq!(out.status.code(), Some(code), "{}", stderr(&out));
    assert_eq!(stdout(&out), text);
    assert_eq!(stderr(&out), "");
}

/// An enabled agent at stage `ingest`, the mock scripted with `bodies`.
fn scripted(bodies: &[String]) -> AgentEnv {
    let e = setup("ingest", true, None);
    let refs: Vec<&str> = bodies.iter().map(String::as_str).collect();
    e.mock.script(&refs);
    e
}

#[test]
fn doctor_reports_a_final_first_reply_as_no_tool_call() {
    // R-1078 (1): the first reply holds no call; no second request.
    let e = scripted(&[final_reply("done")]);
    assert_doctor(&e, 1, "no tool call\n");
    assert_eq!(e.mock.requests().len(), 1);
}

#[test]
fn doctor_reports_a_call_of_another_tool_as_no_tool_call() {
    // R-1078 (2): the call names `records`, not `universe`; no second request.
    let e = scripted(&[tool_reply("c1", "records")]);
    assert_doctor(&e, 1, "no tool call\n");
    assert_eq!(e.mock.requests().len(), 1);
}

#[test]
fn doctor_reports_a_second_call_as_no_final_reply() {
    // R-1078 (3): both replies are calls of `universe`; two requests.
    let e = scripted(&[tool_reply("c1", "universe"), tool_reply("c2", "universe")]);
    assert_doctor(&e, 1, "no final reply\n");
    assert_eq!(e.mock.requests().len(), 2);
}

#[test]
fn doctor_reports_an_empty_final_content_as_no_final_reply() {
    // R-1078 (4): the second reply has no call and an empty `content`; kills `&&` -> `||` of the
    // final-reply check in `agent_doctor`.
    let e = scripted(&[tool_reply("c1", "universe"), final_reply("")]);
    assert_doctor(&e, 1, "no final reply\n");
    assert_eq!(e.mock.requests().len(), 2);
}

#[test]
fn doctor_reports_a_status_500_as_http_status_500() {
    // R-1078 (5): the first reply is a 500; one request.
    let e = setup("ingest", true, None);
    e.mock.reply_next(500, "x");
    assert_doctor(&e, 1, "http status 500\n");
    assert_eq!(e.mock.requests().len(), 1);
}

#[test]
fn doctor_reports_a_second_reply_that_is_not_json_as_malformed() {
    // R-1078 (6): reply 1 is a call, reply 2 is not JSON; two requests.
    let e = scripted(&[tool_reply("c1", "universe"), "not json".to_string()]);
    assert_doctor(&e, 1, "malformed reply\n");
    assert_eq!(e.mock.requests().len(), 2);
}

#[test]
fn doctor_reports_a_released_port_as_transport_error() {
    // R-1078 (7): the endpoint is a loopback port nothing listens on; the mock records nothing.
    let port = {
        let listener = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
        listener.local_addr().unwrap().port()
    };
    let model = format!(
        "endpoint = \"http://127.0.0.1:{port}\"\nname = \"m\"\nweights_sha256 = \"{}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
        "a".repeat(64)
    );
    let e = setup("ingest", true, Some(&model));
    assert_doctor(&e, 1, "transport error\n");
    assert_eq!(e.mock.requests(), Vec::<String>::new());
}
