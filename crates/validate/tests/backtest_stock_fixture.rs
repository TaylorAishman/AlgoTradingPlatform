//! V41 (R-1015): with `[[stocks]]` in the config, `tsmom` and `benchmark` trade only the
//! universe symbols that `[[stocks]]` does not name, and their trial hash covers the entries.
//! Card items: `run_and_record`, `Store::backtest_family`, `Fill` (D-332, D-140, D-329).

mod common;

use common::{config, fetched_at, request, store, SYMBOLS};
use pt_config::config::{parse, Config};
use pt_core::clock::FixedClock;
use pt_validate::runner::{run_and_record, BacktestOutcome};
use rust_decimal::Decimal;

/// Tolerance for a literal `f64` metric (standards section 4 row 79).
const METRIC_TOL: f64 = 1e-12;
const ETF_SYMBOLS: [&str; 3] = ["S3", "S4", "S5"];

/// The text of `common::config()` over `symbols`, with `stocks` as `[[stocks]]` entries.
fn config_text(symbols: &[&str], stocks: &[(&str, &str)]) -> Config {
    let mut text = String::new();
    for s in symbols {
        text.push_str(&format!(
            "[[universe]]\nsymbol = \"{s}\"\nasset_class = \"equity\"\nshortable = true\n\n"
        ));
    }
    for (s, cik) in stocks {
        text.push_str(&format!(
            "[[stocks]]\nsymbol = \"{s}\"\ncik = \"{cik}\"\nsic = 3571\n\n"
        ));
    }
    text.push_str(
        "[data]\nfeed = \"csv:synth\"\n\n\
         [strategy]\nlookback_months = [1]\nvol_min_obs = 10\nvol_max_obs = 40\n\n\
         [sizing]\nmax_weight = 0.3\n\n\
         [risk]\nmax_order_notional = 1000000\n",
    );
    parse(&text).expect("fixture config parses")
}

/// The stock fixture: S1 and S2 named as stocks, S3 to S5 left as ETFs.
fn stock_config() -> Config {
    config_text(&SYMBOLS, &[("S1", "1001"), ("S2", "1002")])
}

/// The ETF config: the universe S3, S4, S5 and no `[[stocks]]`.
fn etf_config() -> Config {
    config_text(&ETF_SYMBOLS, &[])
}

fn run(cfg: &Config, strategy: &str) -> (BacktestOutcome, String) {
    let store = store();
    let mut req = request();
    req.strategy = strategy.into();
    let out = run_and_record(&store, cfg, &req, &FixedClock(fetched_at())).expect("run");
    let family = store.backtest_family(out.run_id).expect("family");
    (out, family)
}

fn near(name: &str, got: f64, want: f64) {
    assert!(
        (got - want).abs() <= METRIC_TOL,
        "{name}: got {got}, want {want} within {METRIC_TOL}"
    );
}

fn assert_etf_fills(out: &BacktestOutcome, count: usize) {
    assert_eq!(out.result.fills.len(), count);
    let outside: Vec<String> = out
        .result
        .fills
        .iter()
        .map(|(_, f)| f.symbol.to_string())
        .filter(|s| !ETF_SYMBOLS.contains(&s.as_str()))
        .collect();
    assert!(outside.is_empty(), "fills outside S3 to S5: {outside:?}");
}

#[test]
fn tsmom_with_stocks_trades_only_the_etfs_and_equals_the_etf_config() {
    // R-1015 (1)
    let (out, family) = run(&stock_config(), "tsmom");
    let (etf, _) = run(&etf_config(), "tsmom");
    assert_etf_fills(&out, 38);
    assert_eq!(out.result.equity, etf.result.equity);
    assert_eq!(out.result.fills, etf.result.fills);
    assert_eq!(family, "tsmom-v1");
    let m = &out.metrics;
    near("sharpe", m.sharpe, -1.2918011040001633);
    near("cagr", m.cagr, -0.11571604321252538);
    near("vol", m.vol, 0.10974243377552405);
    near("max_drawdown", m.max_drawdown, 0.20475665020161588);
    near("turnover", m.turnover, 1.2917994352622109);
    assert_eq!(m.cost_total, Decimal::new(277_053_944, 6));
    assert_eq!(m.borrow_total, Decimal::new(27_960_529, 6));
    assert_eq!(m.n_obs, 216);
}

#[test]
fn tsmom_has_three_hashes_for_the_stock_fixture_the_etf_config_and_the_common_config() {
    // R-1015 (2)
    let (stock, _) = run(&stock_config(), "tsmom");
    let (etf, _) = run(&etf_config(), "tsmom");
    let (common_out, _) = run(&config(), "tsmom");
    assert_eq!(
        stock.trial_hash,
        "81a89031bcc8222c044e069d99023078dca95509f386af357c3b84d019660d96"
    );
    assert_eq!(
        etf.trial_hash,
        "ef0718f7cb8fba61eead9b038f33c58d006f4f4fdbdbe8b60e6a333f3b7f4928"
    );
    assert_eq!(
        common_out.trial_hash,
        "a6f7ecf2dd81628742a354bc7a58fcf0846142e0bb7d533e9ba6e827982ff151"
    );
    assert_ne!(stock.result.equity, common_out.result.equity);
}

#[test]
fn benchmark_with_stocks_trades_only_the_etfs_and_equals_the_etf_config() {
    // R-1015 (3)
    let (out, family) = run(&stock_config(), "benchmark");
    let (etf, _) = run(&etf_config(), "benchmark");
    assert_etf_fills(&out, 27);
    assert_eq!(out.result.equity, etf.result.equity);
    assert_eq!(out.result.fills, etf.result.fills);
    assert_eq!(family, "bh-volscaled-v1");
    let m = &out.metrics;
    near("sharpe", m.sharpe, -0.13800056878274428);
    near("cagr", m.cagr, 0.004609444334501944);
    near("vol", m.vol, 0.10600553120241137);
    near("max_drawdown", m.max_drawdown, 0.0992632043923089);
    near("turnover", m.turnover, 0.5627701568974866);
    assert_eq!(m.cost_total, Decimal::new(92_314_627, 6));
    assert_eq!(m.borrow_total, Decimal::ZERO);
    assert_eq!(m.n_obs, 216);
    assert_eq!(
        out.trial_hash,
        "18cc7717f366cabb6915702475ccc3f17a96795ba2bf797e49458c287e4d9625"
    );
    assert_eq!(
        etf.trial_hash,
        "d345f1c62f467e156f88856b023cb8977b53a7675f84f491e402e7964960d622"
    );
}
