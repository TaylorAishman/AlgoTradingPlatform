//! The agent ID derived from the agent specification.

use pt_config::config::Config;
use rust_decimal::Decimal;
use sha2::{Digest, Sha256};

use crate::bundle::{sha256_hex, BUNDLE_VERSION};
use crate::error::AgentError;
use crate::prompt::SYSTEM_PROMPT;

/// Every component that decides what the agent does; any change gives a new agent ID (D-128).
#[derive(Debug)]
pub struct AgentSpec<'a> {
    pub model_name: &'a str,
    pub weights_sha256: &'a str,
    pub prompt_sha256: &'a str,
    pub bundle_version: u32,
    pub tools: &'a [String],
    pub temperature: Decimal,
    pub seeds: &'a [i64],
    pub max_tokens: u32,
    pub max_tool_calls: u32,
}

/// `agent-` and the first 16 lower-case hex characters of the SHA-256 of the canonical text.
pub fn agent_id(spec: &AgentSpec) -> String {
    let digest = Sha256::digest(canonical(spec).as_bytes());
    let hex: String = digest.iter().take(8).map(|b| format!("{b:02x}")).collect();
    format!("agent-{hex}")
}

/// The agent ID of the configured model, prompt and tools (D-344). A seed of `model.seeds` that
/// does not fit `i64` is `AgentError::Invalid`.
pub fn config_agent_id(cfg: &Config) -> Result<String, AgentError> {
    let mut seeds = Vec::new();
    for seed in &cfg.model.seeds {
        let seed = i64::try_from(*seed)
            .map_err(|_| AgentError::Invalid(format!("seed {seed} exceeds i64")))?;
        seeds.push(seed);
    }
    let prompt_sha256 = sha256_hex(SYSTEM_PROMPT);
    Ok(agent_id(&AgentSpec {
        model_name: &cfg.model.name,
        weights_sha256: &cfg.model.weights_sha256,
        prompt_sha256: &prompt_sha256,
        bundle_version: BUNDLE_VERSION,
        tools: &cfg.agent.tools,
        temperature: cfg.model.temperature,
        seeds: &seeds,
        max_tokens: cfg.model.max_tokens,
        max_tool_calls: cfg.agent.max_tool_calls,
    }))
}

/// One line per component. Each text value is written as its byte length, `:`, then the text,
/// so no value can imitate a separator. Tools are sorted; seeds keep their order.
fn canonical(spec: &AgentSpec) -> String {
    let mut text = String::new();
    push_text(&mut text, "model_name", spec.model_name);
    push_text(&mut text, "weights_sha256", spec.weights_sha256);
    push_text(&mut text, "prompt_sha256", spec.prompt_sha256);
    push_text(
        &mut text,
        "bundle_version",
        &spec.bundle_version.to_string(),
    );
    let mut tools: Vec<&String> = spec.tools.iter().collect();
    tools.sort();
    push_text(&mut text, "tools", &tools.len().to_string());
    for tool in tools {
        push_text(&mut text, "tool", tool);
    }
    let temperature = spec.temperature.normalize().to_string();
    push_text(&mut text, "temperature", &temperature);
    push_text(&mut text, "seeds", &spec.seeds.len().to_string());
    for seed in spec.seeds {
        push_text(&mut text, "seed", &seed.to_string());
    }
    push_text(&mut text, "max_tokens", &spec.max_tokens.to_string());
    push_text(
        &mut text,
        "max_tool_calls",
        &spec.max_tool_calls.to_string(),
    );
    text
}

fn push_text(text: &mut String, name: &str, value: &str) {
    text.push_str(&format!("{name}={}:{value}\n", value.len()));
}
