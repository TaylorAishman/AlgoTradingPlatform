//! Shared wiring for the command modules.

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use anyhow::{anyhow, Context};
use pt_agent::agent_id::{agent_id, AgentSpec};
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::prompt::SYSTEM_PROMPT;
use pt_alpaca::auth::Credentials;
use pt_alpaca::endpoints::Endpoints;
use pt_alpaca::http::HttpClient;
use pt_alpaca::limiter::{RateLimiter, Sleeper, SystemClock, ThreadSleeper};
use pt_config::config::Config;
use pt_config::error::ConfigError;
use pt_config::secrets::{load_api_keys, ApiKeys};
use pt_gate::error::GateError;
use pt_gate::owner::{load_owner_file, OwnerFile, Stage};
use pt_store::db::Store;

use std::sync::OnceLock;

static CONFIG_FLAG: OnceLock<Option<PathBuf>> = OnceLock::new();

/// Record the `--config` flag from the one command-line parse, made in `main`.
pub fn set_config_flag(path: Option<PathBuf>) {
    let _ = CONFIG_FLAG.set(path);
}

/// The config path: `--config` first, then `PT_CONFIG`.
pub fn config_path() -> anyhow::Result<PathBuf> {
    if let Some(Some(path)) = CONFIG_FLAG.get() {
        return Ok(path.clone());
    }
    match std::env::var_os("PT_CONFIG") {
        Some(path) if !path.is_empty() => Ok(PathBuf::from(path)),
        _ => Err(anyhow!(
            "no config file: pass --config <PATH> or set PT_CONFIG"
        )),
    }
}

/// Resolve the config path, then read and validate the file.
pub fn load_config() -> anyhow::Result<Config> {
    let path = config_path()?;
    pt_config::config::load(&path).with_context(|| format!("config {}", path.display()))
}

/// The owner-file path: `PT_OWNER_FILE`, else `$HOME/.config/paper-trader/owner.toml`.
pub fn owner_file_path() -> anyhow::Result<PathBuf> {
    match std::env::var_os("PT_OWNER_FILE") {
        Some(path) if !path.is_empty() => Ok(PathBuf::from(path)),
        _ => match std::env::var_os("HOME") {
            Some(home) if !home.is_empty() => Ok(PathBuf::from(home)
                .join(".config")
                .join("paper-trader")
                .join("owner.toml")),
            _ => Err(anyhow!("no owner file: set PT_OWNER_FILE or HOME")),
        },
    }
}

/// The repository root: the nearest ancestor of the working directory that
/// contains `.git`, or the working directory itself.
pub fn repo_root() -> anyhow::Result<PathBuf> {
    let cwd = std::env::current_dir().context("working directory")?;
    let root = cwd
        .ancestors()
        .find(|dir| dir.join(".git").exists())
        .unwrap_or(&cwd)
        .to_path_buf();
    Ok(root)
}

/// Load the owner file. A missing file means stage `backtest`; a file inside
/// the repository is refused.
pub fn load_owner() -> anyhow::Result<OwnerFile> {
    let path = owner_file_path()?;
    let root = repo_root()?;
    load_owner_file(&path, &root).map_err(|err| match err {
        GateError::OwnerFileInRepo => anyhow!(
            "owner file {} must be outside the repository {}",
            path.display(),
            root.display()
        ),
        other => anyhow!(other).context(format!("owner file {}", path.display())),
    })
}

/// Check the owner's stage against a command's minimum stage. Returns the
/// refusal message when the stage is too low. Reads only the owner file.
pub fn stage_refusal(command: &str, required: Stage) -> anyhow::Result<Option<String>> {
    let current = load_owner()?.stage;
    if current >= required {
        return Ok(None);
    }
    Ok(Some(format!(
        "`{command}` needs stage `{}` or later; the owner file grants stage `{}`",
        required.as_str(),
        current.as_str()
    )))
}

/// Refuse a config whose `strategy.id` is neither a registry ID nor the agent
/// ID of the configured `[agent]` and `[model]` (D-44, R-764). Called by `run`,
/// `report` and `signoff report` before they open the store or send a request.
pub fn require_running_strategy(cfg: &Config) -> anyhow::Result<()> {
    let id = cfg.strategy.id.as_str();
    if pt_strategy::registry::IDS.contains(&id) {
        return Ok(());
    }
    let refusal = anyhow!(
        "strategy.id is {id:?}; this binary runs only {} and the configured agent",
        pt_strategy::registry::IDS.join(", ")
    );
    let mut seeds = Vec::new();
    for seed in &cfg.model.seeds {
        match i64::try_from(*seed) {
            Ok(seed) => seeds.push(seed),
            Err(_) => return Err(refusal),
        }
    }
    let prompt_sha256 = sha256_hex(SYSTEM_PROMPT);
    let current_agent = agent_id(&AgentSpec {
        model_name: &cfg.model.name,
        weights_sha256: &cfg.model.weights_sha256,
        prompt_sha256: &prompt_sha256,
        bundle_version: BUNDLE_VERSION,
        tools: &cfg.agent.tools,
        temperature: cfg.model.temperature,
        seeds: &seeds,
        max_tokens: cfg.model.max_tokens,
        max_tool_calls: cfg.agent.max_tool_calls,
    });
    if id != current_agent {
        return Err(refusal);
    }
    Ok(())
}

/// Open the store at `db_path`, creating its parent directory first.
pub fn open_store(db_path: &str) -> anyhow::Result<Store> {
    let path = Path::new(db_path);
    if let Some(parent) = path.parent().filter(|p| !p.as_os_str().is_empty()) {
        std::fs::create_dir_all(parent)
            .with_context(|| format!("creating {}", parent.display()))?;
    }
    Store::open(path).with_context(|| format!("opening store {}", path.display()))
}

/// The alert webhook: `PT_ALERT_WEBHOOK_URL` when set and non-empty, else the
/// owner file's.
pub fn alert_webhook(owner_url: Option<String>) -> Option<String> {
    match std::env::var("PT_ALERT_WEBHOOK_URL") {
        Ok(url) if !url.is_empty() => Some(url),
        _ => owner_url,
    }
}

/// Load the API keys from the environment or `PT_SECRETS_FILE`. A failure names
/// the variables to set and never includes a key value.
pub fn load_keys() -> anyhow::Result<ApiKeys> {
    let env: BTreeMap<String, String> =
        ["APCA_API_KEY_ID", "APCA_API_SECRET_KEY", "PT_SECRETS_FILE"]
            .iter()
            .filter_map(|name| std::env::var(name).ok().map(|v| ((*name).to_string(), v)))
            .collect();
    load_api_keys(&env).map_err(|err| match err {
        ConfigError::MissingCredentials => anyhow!(
            "API keys are missing: set both APCA_API_KEY_ID and APCA_API_SECRET_KEY, \
             or set PT_SECRETS_FILE to a TOML file with key_id and secret_key"
        ),
        other => anyhow!("API keys could not be loaded from PT_SECRETS_FILE: {other}"),
    })
}

/// Read the URL override `name`. An unset variable is `None`; a set value
/// that is UTF-8 is returned as it is, the empty text included. A set value
/// that is not UTF-8 is an error that names the variable and holds no part
/// of the value (D-336).
pub fn url_override(name: &str) -> anyhow::Result<Option<String>> {
    match std::env::var_os(name) {
        None => Ok(None),
        Some(value) => match value.into_string() {
            Ok(text) => Ok(Some(text)),
            Err(_) => Err(anyhow!("{name} is set to a value that is not UTF-8")),
        },
    }
}

/// The hosts of the client: `Endpoints::production()` when neither
/// `PT_ALPACA_TRADING_URL` nor `PT_ALPACA_DATA_URL` is set, else
/// `Endpoints::with_overrides`, which refuses a host that is not loopback.
/// Called by `dispatch` after `load_keys`, for a command with a minimum
/// stage, and by `build_client`.
pub fn endpoints() -> anyhow::Result<Endpoints> {
    let trading = url_override("PT_ALPACA_TRADING_URL")?;
    let data = url_override("PT_ALPACA_DATA_URL")?;
    if trading.is_some() || data.is_some() {
        Ok(Endpoints::with_overrides(
            trading.as_deref(),
            data.as_deref(),
        )?)
    } else {
        Ok(Endpoints::production())
    }
}

/// Load the keys and build the Alpaca client. The hosts come from
/// `endpoints`. The client sends at most `max_requests_per_minute` requests
/// per minute, the value of `data.max_requests_per_minute` in the config.
pub fn build_client(max_requests_per_minute: u32) -> anyhow::Result<HttpClient> {
    let keys = load_keys()?;
    let endpoints = endpoints()?;
    let creds = Credentials::new(
        keys.key_id.expose().to_string(),
        keys.secret_key.expose().to_string(),
    );
    let sleeper: Arc<dyn Sleeper> = Arc::new(ThreadSleeper);
    let limiter = RateLimiter::new(
        max_requests_per_minute,
        Arc::new(SystemClock::new()),
        sleeper.clone(),
    )?;
    Ok(HttpClient::new(endpoints, creds, limiter, sleeper))
}

/// Write one JSON log line to stderr. Stdout is kept for command results.
pub fn log(level: &str, message: &str) {
    let line = serde_json::json!({
        "ts": chrono::Utc::now().to_rfc3339(),
        "level": level,
        "message": message,
    });
    eprintln!("{line}");
}
