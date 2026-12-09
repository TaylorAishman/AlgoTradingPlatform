//! The error type for `pt-text`.

use thiserror::Error;

/// Errors raised by the text functions.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum TextError {
    #[error("too few articles")]
    TooFewArticles,
    #[error("singular system")]
    Singular,
    #[error("non-finite value")]
    NonFinite,
}
