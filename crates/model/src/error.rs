//! The error type for `pt-model`.

use thiserror::Error;

/// Errors raised by the model client.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum ModelError {
    #[error("model endpoint not allowed: {0}")]
    EndpointNotAllowed(String),
    #[error("model request timed out")]
    Timeout,
    #[error("model returned HTTP status {status}")]
    Http { status: u16 },
    #[error("malformed model reply: {0}")]
    Malformed(String),
    #[error("transport error: {0}")]
    Transport(String),
}
