//! The loopback HTTP client of the model endpoint.

use std::time::{Duration, Instant};

use pt_core::loopback::is_loopback;

use crate::error::ModelError;
use crate::wire::{parse_reply, request_json, ChatReply, ChatRequest};

/// A blocking client of one loopback model endpoint (Arch 6.7).
#[derive(Debug)]
pub struct ModelClient {
    url: String,
    agent: ureq::Agent,
}

impl ModelClient {
    /// Builds a client that posts to `endpoint` followed by `path`.
    /// Refuses an endpoint that is not loopback (R-836), a `path` that is
    /// not empty and does not start with `/`, and a joined URL that is not
    /// loopback, so `path` cannot move the request to another host.
    /// The client ignores proxy environment variables, so the request
    /// always goes straight to the loopback endpoint.
    pub fn new(endpoint: &str, path: &str, timeout: Duration) -> Result<Self, ModelError> {
        if !is_loopback(endpoint) {
            return Err(ModelError::EndpointNotAllowed(endpoint.to_string()));
        }
        let url = format!("{endpoint}{path}");
        if !(path.is_empty() || path.starts_with('/')) || !is_loopback(&url) {
            return Err(ModelError::EndpointNotAllowed(url));
        }
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(timeout))
            .max_redirects(0)
            .proxy(None)
            .build()
            .into();
        Ok(Self { url, agent })
    }

    /// Sends one `POST` of `request_json(req)` and parses the reply (R-838).
    /// Never retried and never redirected, so a 3xx is `Http`. Any status
    /// other than 200 is `Http` before the body is read, so a failed body
    /// read cannot hide it. `latency_ms` is the wall time of the whole request.
    pub fn chat(&self, req: &ChatRequest) -> Result<ChatReply, ModelError> {
        let body = request_json(req);
        let start = Instant::now();
        let sent = self
            .agent
            .post(&self.url)
            .header("Content-Type", "application/json")
            .send(body.as_str());
        let mut resp = sent.map_err(agent_error)?;
        let status = resp.status().as_u16();
        if status != 200 {
            return Err(ModelError::Http { status });
        }
        let raw = resp.body_mut().read_to_string().map_err(agent_error)?;
        let latency_ms = u64::try_from(start.elapsed().as_millis()).unwrap_or(u64::MAX);
        let (message, prompt_tokens, completion_tokens) = parse_reply(&raw)?;
        Ok(ChatReply {
            message,
            prompt_tokens,
            completion_tokens,
            latency_ms,
            raw,
        })
    }
}

/// A timeout of the agent is `Timeout` (R-839); every other failure is `Transport`.
fn agent_error(e: ureq::Error) -> ModelError {
    match e {
        ureq::Error::Timeout(_) => ModelError::Timeout,
        other => ModelError::Transport(other.to_string()),
    }
}
