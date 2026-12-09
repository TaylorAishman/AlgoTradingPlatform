//! The error type for `pt-agent`.

use thiserror::Error;

/// Errors raised by the agent: refused tool calls, refused proposals and failures of its inputs.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AgentError {
    #[error("tool call refused: {0}")]
    Tool(String),
    #[error("proposal refused: {0}")]
    Proposal(String),
    #[error("model error: {0}")]
    Model(String),
    #[error("store error: {0}")]
    Store(String),
    #[error("strategy error: {0}")]
    Strategy(String),
    #[error("invalid input: {0}")]
    Invalid(String),
}

/// A refused tool call.
pub type ToolError = AgentError;

/// A refused proposal.
pub type ProposalError = AgentError;
