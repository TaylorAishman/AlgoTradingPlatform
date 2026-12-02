//! The borrowed context every live operation runs against.

use chrono::{DateTime, Utc};
use pt_alpaca::http::HttpClient;
use pt_config::config::Config;
use pt_core::clock::Clock;
use pt_gate::gate::Gate;
use pt_ops::alert::{Alerter, Level};
use pt_ops::error::OpsError;
use pt_store::db::Store;
use pt_strategy::strategy::Strategy;

use crate::error::LiveError;

/// Everything a live operation needs, borrowed from its owner.
pub struct LiveContext<'a> {
    pub store: &'a Store,
    pub cfg: &'a Config,
    pub gate: &'a Gate,
    pub http: &'a HttpClient,
    pub clock: &'a dyn Clock,
    pub alerter: &'a Alerter,
    pub strategy: &'a dyn Strategy,
    pub code_version: &'a str,
}

/// Raises one warning of `settle` or `rebalance` through `Alerter::try_alert` at
/// `Level::Warn` with no run id (D-103). `OpsError::Store(e)` gives `LiveError::Store(e)`;
/// `OpsError::Io(e)` gives `LiveError::Invalid("alert <code>: <e>")` (D-102). A failed
/// store write is returned, so the state change it announces does not happen.
pub(crate) fn warn(
    ctx: &LiveContext,
    code: &str,
    message: &str,
    at: DateTime<Utc>,
) -> Result<(), LiveError> {
    match ctx
        .alerter
        .try_alert(ctx.store, Level::Warn, code, message, None, at)
    {
        Ok(_) => Ok(()),
        Err(OpsError::Store(e)) => Err(LiveError::Store(e)),
        Err(OpsError::Io(e)) => Err(LiveError::Invalid(format!("alert {code}: {e}"))),
    }
}
