//! R-825: the registry ID list and the `[tools]` defaults.

use pt_strategy::registry::{ToolParams, IDS};
use pt_strategy::{benchmark, tsmom};

/// Tolerance for the f64 defaults: they are exact literals, so the
/// tightest bound that survives a parse round-trip (R-825, ST-28).
const TOL: f64 = 1e-12;

#[test]
fn ids_hold_the_sixteen_ids_in_order() {
    // R-825, D-140
    let expected = [
        "tsmom-v1",
        "bh-volscaled-v1",
        "tsmom-combo-v1",
        "sma10-v1",
        "trend-ema-v1",
        "xsmom-v1",
        "erc-v1",
        "pairs-ggr-v1",
        "alpha101-006-v1",
        "alpha101-009-v1",
        "alpha101-012-v1",
        "alpha101-023-v1",
        "alpha101-101-v1",
        "gpa-v1",
        "lazy-prices-v1",
        "sestm-v1",
    ];
    assert_eq!(IDS.len(), 16);
    assert_eq!(IDS, expected);
}

#[test]
fn first_two_ids_equal_the_landed_constants() {
    // R-825
    assert_eq!(IDS[0], tsmom::ID);
    assert_eq!(IDS[1], benchmark::ID);
}

#[test]
fn tool_params_default_holds_the_tools_defaults() {
    // R-825, D-140
    let p = ToolParams::default();
    assert!((p.trend_ema_alpha - 0.2).abs() < TOL);
    assert_eq!(p.trend_ema_months, 36);
    assert_eq!(p.pairs_count, 20);
    assert!((p.pairs_entry_sigmas - 2.0).abs() < TOL);
    assert_eq!(p.sestm_long_short, 50);
}
