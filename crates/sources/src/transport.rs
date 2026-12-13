//! HTTP, Alpaca and file transports that fetch a source request.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::time::Duration;

use pt_alpaca::limiter::Sleeper;
use pt_config::secrets::Secret;
use pt_config::sources::{IngestCfg, SourceCfg};
use pt_core::loopback::is_loopback;

use crate::error::SourcesError;

/// The status and the body of one reply, whatever the status.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Fetched {
    pub status: u16,
    pub body: Vec<u8>,
}

/// Fetches one expanded request of a source.
pub trait Transport {
    fn get(&self, source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError>;
}

/// Sends one `GET` per request to the host of the source (Arch 6.4).
#[derive(Debug)]
pub struct HttpTransport {
    agent: ureq::Agent,
    user_agent: String,
    max_body_bytes: u64,
    secrets: BTreeMap<String, Secret>,
    base_urls: BTreeMap<String, String>,
}

impl HttpTransport {
    /// A transport that sends each request to `sources[].host`.
    pub fn new(
        cfg: &IngestCfg,
        secrets: BTreeMap<String, Secret>,
        sleeper: Arc<dyn Sleeper>,
    ) -> Result<Self, SourcesError> {
        Self::with_base_urls(cfg, secrets, sleeper, BTreeMap::new())
    }

    /// `base_urls` maps a source name to a URL used in place of `sources[].host`; each must
    /// pass `is_loopback`, else `SourcesError::Host`.
    pub fn with_base_urls(
        cfg: &IngestCfg,
        secrets: BTreeMap<String, Secret>,
        _sleeper: Arc<dyn Sleeper>,
        base_urls: BTreeMap<String, String>,
    ) -> Result<Self, SourcesError> {
        for url in base_urls.values() {
            if !is_loopback(url) {
                return Err(SourcesError::Host(url.clone()));
            }
        }
        // Direct only and no redirect (D-194, D-195): a source key never reaches a proxy or
        // the host named by a `location` header.
        let agent: ureq::Agent = ureq::Agent::config_builder()
            .http_status_as_error(false)
            .timeout_global(Some(Duration::from_secs(u64::from(cfg.timeout_secs))))
            .max_redirects(0)
            .proxy(None)
            .build()
            .into();
        Ok(Self {
            agent,
            user_agent: cfg.user_agent.clone(),
            max_body_bytes: cfg.max_body_bytes,
            secrets,
            base_urls,
        })
    }
}

impl Transport for HttpTransport {
    /// A missing secret is refused before any request. Every status is returned as
    /// `Fetched`; a body over `max_body_bytes` is `TooLarge`.
    fn get(&self, source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        if !request.starts_with('/') {
            return Err(SourcesError::Path(request.to_string()));
        }
        let base = match self.base_urls.get(&source.name) {
            Some(url) => url.as_str(),
            None => source.host.as_str(),
        };
        let url = format!("{base}{request}");
        let mut call = self.agent.get(&url).header("User-Agent", &self.user_agent);
        if !source.auth_header.is_empty() {
            let Some(secret) = self.secrets.get(&source.secret) else {
                return Err(SourcesError::Secret(source.secret.clone()));
            };
            call = call.header(source.auth_header.as_str(), secret.expose());
        }
        let mut resp = call.call().map_err(agent_error)?;
        let status = resp.status().as_u16();
        let body = resp
            .body_mut()
            .with_config()
            .limit(self.max_body_bytes)
            .read_to_vec()
            .map_err(agent_error)?;
        Ok(Fetched { status, body })
    }
}

/// A body over the limit is `TooLarge`; every other failure is `Transport`. The text of a
/// `ureq` error names no header value, so it holds no key.
fn agent_error(e: ureq::Error) -> SourcesError {
    match e {
        ureq::Error::BodyExceedsLimit(_) => SourcesError::TooLarge,
        other => SourcesError::Transport(other.to_string()),
    }
}
