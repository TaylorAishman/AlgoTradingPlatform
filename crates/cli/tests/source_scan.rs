//! Source scans of `crates/cli/src`.

// R-591 (D-59, AF-24): `cli.rs` carries no blanket lint exemption.
#[test]
fn cli_rs_has_no_inner_allow_attribute() {
    let src = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/src/cli.rs")).unwrap();
    let squeezed: String = src.split_whitespace().collect();
    assert!(
        !squeezed.contains("#![allow("),
        "crates/cli/src/cli.rs still holds `#![allow(`"
    );
}
