//! The error type for `pt-sources`.

use thiserror::Error;

/// Errors raised while fetching, storing and extracting source data.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum SourcesError {
    #[error("invalid request template: {0}")]
    Template(String),
    #[error("body does not match the mapping: {0}")]
    Shape(String),
    #[error("body exceeds the size limit")]
    TooLarge,
    #[error("missing source secret: {0}")]
    Secret(String),
    #[error("host not allowed: {0}")]
    Host(String),
    #[error("invalid path: {0}")]
    Path(String),
    #[error("unknown source: {0}")]
    UnknownSource(String),
    #[error("unexpected HTTP status {0}")]
    Status(u16),
    #[error("transport error: {0}")]
    Transport(String),
    #[error("store error: {0}")]
    Store(String),
}
