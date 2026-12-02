//! R-653: `cancel_open` recognises the 422 of a cancel through the predicate
//! of `AlpacaError`, not through a status range.

mod common;

use common::LiveFixture;
use pt_gate::owner::Stage;
use pt_live::killswitch::cancel_open;

/// The source of `killswitch.rs` with every `//` comment removed.
fn killswitch_code() -> String {
    let path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/killswitch.rs");
    let text = std::fs::read_to_string(path).expect("read killswitch.rs");
    text.lines()
        .map(|line| line.split("//").next().unwrap_or(""))
        .collect::<Vec<_>>()
        .join("\n")
}

// R-653: the predicate is named in the code.
#[test]
fn killswitch_names_the_not_cancelable_predicate() {
    let needle = ["is_not", "cancelable"].join("_");
    assert!(
        killswitch_code().contains(&needle),
        "killswitch.rs must call {needle}"
    );
}

// R-653: no status range comparison in the code.
#[test]
fn killswitch_has_no_status_range_comparison() {
    let code = killswitch_code();
    for op in [">", "<"] {
        let needle = format!("{} {op}", "status");
        assert!(
            !code.contains(&needle),
            "killswitch.rs code holds `{needle}`"
        );
    }
}

// R-653 edge case: no open order -> Ok(0) and no DELETE recorded.
#[test]
fn cancel_open_without_open_order_returns_zero_and_sends_no_delete() {
    let fx = LiveFixture::new(Stage::Paper);

    let n = cancel_open(&fx.ctx()).expect("cancel_open");

    assert_eq!(n, 0);
    let deletes = fx
        .mock
        .requests()
        .iter()
        .filter(|r| r.method == "DELETE")
        .count();
    assert_eq!(deletes, 0);
}
