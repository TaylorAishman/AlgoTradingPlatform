//! API key types whose `Debug` and `Display` never print the value.

use std::collections::BTreeMap;
use std::fmt;

use crate::error::ConfigError;

/// A secret string. Printing it shows `***`; use [`Secret::expose`] to read it.
#[derive(Clone)]
pub struct Secret(String);

impl Secret {
    pub fn new(value: String) -> Self {
        Self(value)
    }

    /// The underlying value, for deliberate use only.
    pub fn expose(&self) -> &str {
        &self.0
    }
}

impl fmt::Debug for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("Secret(***)")
    }
}

impl fmt::Display for Secret {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str("***")
    }
}

/// Alpaca API credentials.
#[derive(Debug, Clone)]
pub struct ApiKeys {
    pub key_id: Secret,
    pub secret_key: Secret,
}

/// Load API keys from an environment map (`APCA_API_KEY_ID`, `APCA_API_SECRET_KEY`).
///
/// Both variables must be present and non-empty, otherwise
/// [`ConfigError::MissingCredentials`] is returned.
pub fn load_api_keys(env: &BTreeMap<String, String>) -> Result<ApiKeys, ConfigError> {
    let get = |name: &str| env.get(name).filter(|v| !v.is_empty());
    if let (Some(id), Some(secret)) = (get("APCA_API_KEY_ID"), get("APCA_API_SECRET_KEY")) {
        return Ok(ApiKeys {
            key_id: Secret::new(id.clone()),
            secret_key: Secret::new(secret.clone()),
        });
    }
    match get("PT_SECRETS_FILE") {
        Some(path) => load_from_file(path),
        None => Err(ConfigError::MissingCredentials),
    }
}

/// The secrets file: the Alpaca keys and the optional `[sources]` table (D-164).
/// Any other top-level key is refused. The Alpaca keys are optional here so that
/// source keys load when the Alpaca keys come from the environment;
/// `load_from_file` still requires both.
#[derive(serde::Deserialize)]
#[serde(deny_unknown_fields)]
struct SecretsFile {
    key_id: Option<String>,
    secret_key: Option<String>,
    #[serde(default)]
    sources: BTreeMap<String, String>,
}

/// Load the source keys of table `[sources]` of the file named by `PT_SECRETS_FILE`.
///
/// No `PT_SECRETS_FILE` and no `[sources]` table each give an empty map. Error
/// texts never quote the file content.
pub fn load_source_secrets(
    env: &BTreeMap<String, String>,
) -> Result<BTreeMap<String, Secret>, ConfigError> {
    let Some(path) = env.get("PT_SECRETS_FILE").filter(|v| !v.is_empty()) else {
        return Ok(BTreeMap::new());
    };
    let text = read_secrets_text(path)?;
    let file: SecretsFile = toml::from_str(&text).map_err(|_| secrets_parse_error())?;
    Ok(file
        .sources
        .into_iter()
        .map(|(name, key)| (name, Secret::new(key)))
        .collect())
}

fn read_secrets_text(path: &str) -> Result<String, ConfigError> {
    check_mode(path)?;
    std::fs::read_to_string(path).map_err(|e| ConfigError::Io(e.to_string()))
}

/// Parse errors may quote file content, so report only the location-free kind.
fn secrets_parse_error() -> ConfigError {
    ConfigError::Parse("secrets file is not valid".to_string())
}

fn load_from_file(path: &str) -> Result<ApiKeys, ConfigError> {
    let text = read_secrets_text(path)?;
    let file: SecretsFile = toml::from_str(&text).map_err(|_| secrets_parse_error())?;
    let (Some(key_id), Some(secret_key)) = (file.key_id, file.secret_key) else {
        return Err(secrets_parse_error());
    };
    if key_id.is_empty() || secret_key.is_empty() {
        return Err(ConfigError::MissingCredentials);
    }
    Ok(ApiKeys {
        key_id: Secret::new(key_id),
        secret_key: Secret::new(secret_key),
    })
}

/// Refuse a secrets file that group or others can read or write (R-042).
#[cfg(unix)]
fn check_mode(path: &str) -> Result<(), ConfigError> {
    use std::os::unix::fs::PermissionsExt;
    let meta = std::fs::metadata(path).map_err(|e| ConfigError::Io(e.to_string()))?;
    let mode = meta.permissions().mode() & 0o777;
    if mode & 0o077 != 0 {
        return Err(ConfigError::InsecureSecretsFile(format!(
            "{path} has mode {mode:o}; expected 600 or 400"
        )));
    }
    Ok(())
}

#[cfg(not(unix))]
fn check_mode(_path: &str) -> Result<(), ConfigError> {
    Ok(())
}
