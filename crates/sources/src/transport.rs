//! HTTP, Alpaca and file transports that fetch a source request.

use std::collections::BTreeMap;
use std::fmt;
use std::io::ErrorKind;
use std::path::{Component, Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use pt_alpaca::error::AlpacaError;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{MonoClock, RateLimiter, Sleeper, SystemClock};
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

/// Sends one `GET` per request to the host of the source (Arch 6.4), taking one slot of the
/// rate limiter of the source first (R-778).
pub struct HttpTransport {
    agent: ureq::Agent,
    user_agent: String,
    max_body_bytes: u64,
    secrets: BTreeMap<String, Secret>,
    base_urls: BTreeMap<String, String>,
    clock: Arc<dyn MonoClock>,
    sleeper: Arc<dyn Sleeper>,
    limiters: Mutex<BTreeMap<String, Arc<RateLimiter>>>,
}

/// Prints each secret as `***` and nothing of the clock, the sleeper or the limiters, so the
/// text is the same before and after a `get` (D-294).
impl fmt::Debug for HttpTransport {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("HttpTransport")
            .field("user_agent", &self.user_agent)
            .field("max_body_bytes", &self.max_body_bytes)
            .field("secrets", &self.secrets)
            .field("base_urls", &self.base_urls)
            .finish_non_exhaustive()
    }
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
        sleeper: Arc<dyn Sleeper>,
        base_urls: BTreeMap<String, String>,
    ) -> Result<Self, SourcesError> {
        let clock: Arc<dyn MonoClock> = Arc::new(SystemClock::new());
        Self::with_clock(cfg, secrets, clock, sleeper, base_urls)
    }

    /// `with_base_urls` with the clock of the per-source rate limiters injected (D-293).
    pub fn with_clock(
        cfg: &IngestCfg,
        secrets: BTreeMap<String, Secret>,
        clock: Arc<dyn MonoClock>,
        sleeper: Arc<dyn Sleeper>,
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
            clock,
            sleeper,
            limiters: Mutex::new(BTreeMap::new()),
        })
    }

    /// The limiter of `source.name`, created from the limit of the first `SourceCfg` of that
    /// name and kept. A limit of 0 is `Transport` and keeps no limiter.
    fn limiter(&self, source: &SourceCfg) -> Result<Arc<RateLimiter>, SourcesError> {
        let mut limiters = self.limiters.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(limiter) = limiters.get(&source.name) {
            return Ok(Arc::clone(limiter));
        }
        let limiter = RateLimiter::new(
            source.max_requests_per_minute,
            Arc::clone(&self.clock),
            Arc::clone(&self.sleeper),
        )
        .map_err(|e| SourcesError::Transport(e.to_string()))?;
        let limiter = Arc::new(limiter);
        limiters.insert(source.name.clone(), Arc::clone(&limiter));
        Ok(limiter)
    }
}

impl Transport for HttpTransport {
    /// A missing secret is refused before any request and takes no rate-limiter slot. Every
    /// status is returned as `Fetched`; a body over `max_body_bytes` is `TooLarge`.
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
        // The lock on the limiter map is released inside `limiter`, so a full window of one
        // source delays no other source.
        self.limiter(source)?.acquire();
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

/// Sends each request through `HttpClient::get_data` (R-779), which carries the Alpaca keys,
/// limiter and retries; it takes no slot of R-778 (D-294).
#[derive(Debug)]
pub struct AlpacaTransport<'a> {
    http: &'a HttpClient,
}

impl<'a> AlpacaTransport<'a> {
    pub fn new(http: &'a HttpClient) -> Self {
        Self { http }
    }
}

impl Transport for AlpacaTransport<'_> {
    /// A 2xx is `Fetched` with status 200 and the body. A rejected request is `Fetched` with
    /// its status and the reply body; a 5xx or 429 left after the retries of `get_data` is
    /// `Fetched` with that status and an empty body. Every other failure is `Transport`.
    fn get(&self, _source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        if !request.starts_with('/') {
            return Err(SourcesError::Path(request.to_string()));
        }
        match self.http.get_data(request) {
            Ok(body) => Ok(Fetched {
                status: 200,
                body: body.into_bytes(),
            }),
            Err(AlpacaError::Rejected { status, message }) => Ok(Fetched {
                status,
                body: message.into_bytes(),
            }),
            Err(AlpacaError::Server { status }) => Ok(Fetched {
                status,
                body: Vec::new(),
            }),
            Err(AlpacaError::RateLimited) => Ok(Fetched {
                status: 429,
                body: Vec::new(),
            }),
            Err(other) => Err(SourcesError::Transport(other.to_string())),
        }
    }
}

/// Reads a request as a file path relative to `root` (R-780).
#[derive(Debug, Clone)]
pub struct FileTransport {
    root: PathBuf,
}

impl FileTransport {
    pub fn new(root: PathBuf) -> Self {
        Self { root }
    }
}

impl Transport for FileTransport {
    /// An empty request, an absolute path or a `..` component is `Path` before any file is
    /// touched. A symlink whose target is outside the root is `Path` too. A missing file is
    /// `Fetched` with status 404 and an empty body; a file is status 200 with its bytes. Every
    /// other failure, such as a directory, is `Transport`.
    fn get(&self, _source: &SourceCfg, request: &str) -> Result<Fetched, SourcesError> {
        if !stays_below_root(Path::new(request)) {
            return Err(SourcesError::Path(request.to_string()));
        }
        let path = self.root.join(request);
        let resolved = match path.canonicalize() {
            Ok(resolved) => resolved,
            Err(e) if e.kind() == ErrorKind::NotFound => return Ok(not_found()),
            Err(e) => return Err(SourcesError::Transport(e.to_string())),
        };
        let root = self
            .root
            .canonicalize()
            .map_err(|e| SourcesError::Transport(e.to_string()))?;
        if !resolved.starts_with(&root) {
            return Err(SourcesError::Path(request.to_string()));
        }
        match std::fs::read(&resolved) {
            Ok(body) => Ok(Fetched { status: 200, body }),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(not_found()),
            Err(e) => Err(SourcesError::Transport(e.to_string())),
        }
    }
}

/// True when `path` has at least one component and every component is a name or `.`.
fn stays_below_root(path: &Path) -> bool {
    let mut names = 0_usize;
    for component in path.components() {
        match component {
            Component::Normal(_) => names += 1,
            Component::CurDir => {}
            Component::ParentDir | Component::RootDir | Component::Prefix(_) => return false,
        }
    }
    names > 0
}

fn not_found() -> Fetched {
    Fetched {
        status: 404,
        body: Vec::new(),
    }
}
