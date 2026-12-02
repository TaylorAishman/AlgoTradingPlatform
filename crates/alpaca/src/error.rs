//! The error type for `pt-alpaca`.

use thiserror::Error;

/// Errors raised by the Alpaca REST client.
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum AlpacaError {
    #[error("endpoint not allowed: {0}")]
    EndpointNotAllowed(String),
    #[error("rate limited")]
    RateLimited,
    #[error("server error: HTTP {status}")]
    Server { status: u16 },
    #[error("request rejected with HTTP {status}: {message}")]
    Rejected { status: u16, message: String },
    #[error("feed {feed} is not permitted: {message}")]
    FeedNotPermitted { feed: String, message: String },
    #[error("the order permit does not match the order")]
    PermitMismatch,
    #[error("unexpected bar time: {0}")]
    UnexpectedBarTime(String),
    #[error("parse error: {0}")]
    Parse(String),
    #[error("transport error: {0}")]
    Transport(String),
    #[error("invalid argument: {0}")]
    Invalid(String),
}

impl AlpacaError {
    /// True when the broker refused an order itself (HTTP 403 or 422), as
    /// opposed to a transport, server or request-shape problem.
    pub fn is_order_reject(&self) -> bool {
        matches!(
            self,
            AlpacaError::Rejected {
                status: 403 | 422,
                ..
            }
        )
    }

    /// True exactly for `Rejected` with status 422: the broker's answer to the cancel of
    /// an order that can no longer be cancelled (D-101). `is_order_reject` is unchanged.
    pub fn is_not_cancelable(&self) -> bool {
        matches!(self, AlpacaError::Rejected { status: 422, .. })
    }
}
