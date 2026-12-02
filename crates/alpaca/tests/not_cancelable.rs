use pt_alpaca::error::AlpacaError;

fn rejected(status: u16, message: &str) -> AlpacaError {
    AlpacaError::Rejected {
        status,
        message: message.to_string(),
    }
}

/// R-652: HTTP 422 with the broker's message is not cancelable.
#[test]
fn rejected_422_with_message_is_not_cancelable() {
    assert!(rejected(422, "order is not cancelable").is_not_cancelable());
}

/// R-652: HTTP 422 with an empty message is not cancelable.
#[test]
fn rejected_422_with_empty_message_is_not_cancelable() {
    assert!(rejected(422, "").is_not_cancelable());
}

/// R-652: other statuses of `Rejected`, including 0 and 65535, are not.
#[test]
fn rejected_other_statuses_are_not_not_cancelable() {
    for status in [400, 401, 403, 404, 409, 0, 65535] {
        assert!(
            !rejected(status, "order is not cancelable").is_not_cancelable(),
            "status {status}"
        );
        assert!(
            !rejected(status, "").is_not_cancelable(),
            "status {status}, empty message"
        );
    }
}

/// R-652: other error kinds are not.
#[test]
fn other_error_kinds_are_not_not_cancelable() {
    let others = [
        AlpacaError::Server { status: 500 },
        AlpacaError::RateLimited,
        AlpacaError::Transport("t".to_string()),
        AlpacaError::Parse("p".to_string()),
        AlpacaError::Invalid("i".to_string()),
    ];
    for e in others {
        assert!(!e.is_not_cancelable(), "{e:?}");
    }
}
