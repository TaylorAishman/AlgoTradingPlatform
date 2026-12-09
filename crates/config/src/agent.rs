//! The agent sections: `[model]`, `[agent]` and `[tools]`.

use std::collections::BTreeSet;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use serde::{Deserialize, Deserializer};

use crate::config::Config;
use crate::error::ConfigError;

/// The local model the agent calls.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ModelCfg {
    pub endpoint: String,
    pub path: String,
    pub name: String,
    pub weights_sha256: String,
    #[serde(deserialize_with = "optional_date_from_str")]
    pub training_cutoff: Option<NaiveDate>,
    pub temperature: Decimal,
    pub seeds: Vec<u64>,
    pub max_tokens: u32,
    pub timeout_secs: u32,
}

impl Default for ModelCfg {
    fn default() -> Self {
        Self {
            endpoint: String::new(),
            path: "/v1/chat/completions".into(),
            name: String::new(),
            weights_sha256: String::new(),
            training_cutoff: None,
            temperature: Decimal::ZERO,
            seeds: vec![1, 2, 3],
            max_tokens: 1024,
            timeout_secs: 120,
        }
    }
}

fn optional_date_from_str<'de, D: Deserializer<'de>>(d: D) -> Result<Option<NaiveDate>, D::Error> {
    let text = String::deserialize(d)?;
    let date = text.parse().map_err(serde::de::Error::custom)?;
    Ok(Some(date))
}

/// The agent switch, its tools and its limits.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct AgentCfg {
    pub enabled: bool,
    pub tools: Vec<String>,
    pub max_tool_calls: u32,
    pub max_bundle_bytes: u64,
    pub max_text_chars: u32,
    pub price_sessions: u32,
    pub signoff_min_sessions: u32,
    pub signoff_max_invalid_fraction: Decimal,
}

impl Default for AgentCfg {
    fn default() -> Self {
        Self {
            enabled: false,
            tools: Vec::new(),
            max_tool_calls: 8,
            max_bundle_bytes: 60_000,
            max_text_chars: 400,
            price_sessions: 21,
            signoff_min_sessions: 63,
            signoff_max_invalid_fraction: Decimal::new(5, 2),
        }
    }
}

/// The parameters of the quant tools the agent can call.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct ToolsCfg {
    pub trend_ema_alpha: Decimal,
    pub trend_ema_months: u32,
    pub pairs_count: u32,
    pub pairs_entry_sigmas: Decimal,
    pub sestm_words_per_side: u32,
    pub sestm_kappa_quantile: Decimal,
    pub sestm_lambda: Decimal,
    pub sestm_min_articles: u32,
    pub sestm_long_short: u32,
    pub bocpd_lambda: Decimal,
    pub bocpd_a: Decimal,
    pub bocpd_b: Decimal,
    pub doc_max_chars: u64,
}

impl Default for ToolsCfg {
    fn default() -> Self {
        Self {
            trend_ema_alpha: Decimal::new(2, 1),
            trend_ema_months: 36,
            pairs_count: 20,
            pairs_entry_sigmas: Decimal::new(2, 0),
            sestm_words_per_side: 50,
            sestm_kappa_quantile: Decimal::new(90, 2),
            sestm_lambda: Decimal::new(5, 0),
            sestm_min_articles: 2000,
            sestm_long_short: 50,
            bocpd_lambda: Decimal::new(250, 0),
            bocpd_a: Decimal::ONE,
            bocpd_b: Decimal::new(1, 4),
            doc_max_chars: 2_000_000,
        }
    }
}

/// Check the rules of `[model]`, then of `[agent]`, then of `[tools]`: their
/// ranges always, their required keys and the tool list only when
/// `agent.enabled` (R-704, R-705, R-706, R-892).
pub(crate) fn validate(cfg: &Config) -> Result<(), ConfigError> {
    let model = &cfg.model;
    let invalid = |key: &str, rule: &str| Err(ConfigError::Invalid(format!("model.{key} {rule}")));
    if !model.path.starts_with('/') {
        return invalid("path", "must start with /");
    }
    if model.temperature < Decimal::ZERO || model.temperature > Decimal::TWO {
        return invalid("temperature", "must be 0 to 2");
    }
    let distinct: BTreeSet<u64> = model.seeds.iter().copied().collect();
    let seeds_fit_i64 = model.seeds.iter().all(|s| i64::try_from(*s).is_ok());
    if !(1..=8).contains(&model.seeds.len())
        || distinct.len() != model.seeds.len()
        || !seeds_fit_i64
    {
        return invalid(
            "seeds",
            "must be 1 to 8 distinct values, each from 0 to 9223372036854775807",
        );
    }
    if !(1..=8192).contains(&model.max_tokens) {
        return invalid("max_tokens", "must be 1 to 8192");
    }
    if !(1..=600).contains(&model.timeout_secs) {
        return invalid("timeout_secs", "must be 1 to 600");
    }
    if cfg.agent.enabled {
        if model.endpoint.is_empty() {
            return invalid("endpoint", "is required when agent.enabled is true");
        }
        if model.name.is_empty() {
            return invalid("name", "is required when agent.enabled is true");
        }
        let hash_ok = model.weights_sha256.len() == 64
            && model.weights_sha256.chars().all(|c| c.is_ascii_hexdigit());
        if !hash_ok {
            return invalid("weights_sha256", "must be 64 hex characters");
        }
        if model.training_cutoff.is_none() {
            return invalid("training_cutoff", "is required when agent.enabled is true");
        }
    }
    let agent = &cfg.agent;
    let agent_invalid =
        |key: &str, rule: &str| Err(ConfigError::Invalid(format!("agent.{key} {rule}")));
    if agent.max_tool_calls > 32 {
        return agent_invalid("max_tool_calls", "must be 0 to 32");
    }
    if !(1000..=1_000_000).contains(&agent.max_bundle_bytes) {
        return agent_invalid("max_bundle_bytes", "must be 1000 to 1000000");
    }
    if !(50..=4000).contains(&agent.max_text_chars) {
        return agent_invalid("max_text_chars", "must be 50 to 4000");
    }
    if !(1..=252).contains(&agent.price_sessions) {
        return agent_invalid("price_sessions", "must be 1 to 252");
    }
    if agent.signoff_min_sessions < 1 {
        return agent_invalid("signoff_min_sessions", "must be at least 1");
    }
    let fraction = agent.signoff_max_invalid_fraction;
    if fraction < Decimal::ZERO || fraction > Decimal::ONE {
        return agent_invalid("signoff_max_invalid_fraction", "must be 0 to 1");
    }
    if agent.enabled {
        if agent.tools.is_empty() {
            return agent_invalid("tools", "must not be empty when agent.enabled is true");
        }
        let distinct: BTreeSet<&String> = agent.tools.iter().collect();
        if distinct.len() != agent.tools.len() {
            return agent_invalid("tools", "must not contain duplicates");
        }
        let lengths_ok = agent
            .tools
            .iter()
            .all(|t| (1..=40).contains(&t.chars().count()));
        if !lengths_ok {
            return agent_invalid("tools", "must hold IDs of 1 to 40 characters");
        }
    }
    let tools = &cfg.tools;
    let tools_invalid =
        |key: &str, rule: &str| Err(ConfigError::Invalid(format!("tools.{key} {rule}")));
    if tools.trend_ema_alpha <= Decimal::ZERO || tools.trend_ema_alpha >= Decimal::ONE {
        return tools_invalid("trend_ema_alpha", "must be in (0, 1)");
    }
    if !(12..=120).contains(&tools.trend_ema_months) {
        return tools_invalid("trend_ema_months", "must be 12 to 120");
    }
    if !(1..=100).contains(&tools.pairs_count) {
        return tools_invalid("pairs_count", "must be 1 to 100");
    }
    if tools.pairs_entry_sigmas <= Decimal::ZERO {
        return tools_invalid("pairs_entry_sigmas", "must be greater than 0");
    }
    if !(1..=500).contains(&tools.sestm_words_per_side) {
        return tools_invalid("sestm_words_per_side", "must be 1 to 500");
    }
    let quantile = tools.sestm_kappa_quantile;
    if quantile < Decimal::ZERO || quantile >= Decimal::ONE {
        return tools_invalid("sestm_kappa_quantile", "must be in [0, 1)");
    }
    if tools.sestm_lambda <= Decimal::ZERO {
        return tools_invalid("sestm_lambda", "must be greater than 0");
    }
    if tools.sestm_min_articles < 10 {
        return tools_invalid("sestm_min_articles", "must be at least 10");
    }
    if tools.sestm_long_short < 1 {
        return tools_invalid("sestm_long_short", "must be at least 1");
    }
    if tools.bocpd_lambda < Decimal::ONE {
        return tools_invalid("bocpd_lambda", "must be at least 1");
    }
    if tools.bocpd_a <= Decimal::ZERO {
        return tools_invalid("bocpd_a", "must be greater than 0");
    }
    if tools.bocpd_b <= Decimal::ZERO {
        return tools_invalid("bocpd_b", "must be greater than 0");
    }
    if tools.doc_max_chars < 1000 {
        return tools_invalid("doc_max_chars", "must be at least 1000");
    }
    Ok(())
}
