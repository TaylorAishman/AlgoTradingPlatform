//! Slow test of R-839 and R-870: `#[ignore]`, run by the scheduled workflow.

use std::time::{Duration, Instant};

use pt_mock_model::server::MockModel;
use pt_model::client::ModelClient;
use pt_model::error::ModelError;
use pt_model::wire::{ChatRequest, Message, Role};
use rust_decimal::Decimal;
use serde_json::json;

// R-839, R-870: a server stalled 10 s with a 2 s timeout gives Timeout in under 4 s.
#[test]
#[ignore]
fn stalled_server_times_out_within_four_seconds() {
    let mock = MockModel::start();
    mock.stall_next(10_000);
    let client =
        ModelClient::new(&mock.url(), "/v1/chat/completions", Duration::from_secs(2)).unwrap();
    let messages = [Message {
        role: Role::User,
        content: Some("hello".to_string()),
        tool_calls: Vec::new(),
        tool_call_id: None,
    }];
    let tools = json!([]);
    let req = ChatRequest {
        model: "local",
        messages: &messages,
        tools: &tools,
        temperature: Decimal::ZERO,
        seed: 7,
        max_tokens: 64,
    };
    let start = Instant::now();
    let result = client.chat(&req);
    let elapsed = start.elapsed();
    assert_eq!(result.unwrap_err(), ModelError::Timeout);
    assert!(elapsed < Duration::from_secs(4), "took {elapsed:?}");
}
