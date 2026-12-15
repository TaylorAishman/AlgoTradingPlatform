//! V38 (R-1012): the trial hash covers the `[[stocks]]` of a config (symbol and sic, not
//! cik) and is unchanged for a config with none. Card items: S1-R32, S1-R28 (D-329).

mod common;

use chrono::NaiveDate;
use pt_config::config::{parse, Config};
use pt_core::clock::FixedClock;
use pt_validate::runner::{run_and_record, trial_hash, BacktestRequest};
use rust_decimal::Decimal;

const BASE: &str = "[[universe]]\nsymbol = \"AAA\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"BBB\"\nasset_class = \"equity\"\nshortable = true\n";

const PARAMS: &str = "lookback_months=[1,3,12]";

const NONE: &str = "3598a4f0dccb8d311cabb52fb1cd22962e32cc678bf338387ef265080e63dcfe";
const ONE_AAA: &str = "c207d92261d2549fcf8de59de50d6271fb99e3a62c238d2869ca40a67774c7a6";
const ONE_AAA_SIC_6021: &str = "c98e9901e1859b33ff8c4338ef77542fbb7fcabab6fc3871e5b329d9d839533d";
const ONE_BBB: &str = "9fef328d515fc8ab2963fe4c61d2e1331f5d2272073d52ab6d7e92ba0ad3a69e";
const TWO_AAA_BBB: &str = "d978a142c65a93906e35ac3968ad5fdd20528b0d69d4ddd47c34b11c267a28a6";
const TWO_BBB_AAA: &str = "f4d8bdef8fce42d8fbdca1c65f6d6231b8c18e28dac532ff55c3d695792703ab";
const RUN_STOCKS: &str = "81a89031bcc8222c044e069d99023078dca95509f386af357c3b84d019660d96";
const RUN_ETF: &str = "a6f7ecf2dd81628742a354bc7a58fcf0846142e0bb7d533e9ba6e827982ff151";

fn date(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("valid date")
}

fn req() -> BacktestRequest {
    BacktestRequest {
        strategy: "tsmom".into(),
        from: date(2024, 3, 1),
        to: date(2024, 12, 30),
        initial_capital: Decimal::new(100_000, 0),
    }
}

/// The base config plus the stated `(symbol, cik, sic)` entries.
fn cfg_with(stocks: &[(&str, &str, u32)]) -> Config {
    let mut text = BASE.to_string();
    text.push_str(
        &stocks
            .iter()
            .map(|(s, cik, sic)| {
                format!("\n[[stocks]]\nsymbol = \"{s}\"\ncik = \"{cik}\"\nsic = {sic}\n")
            })
            .collect::<String>(),
    );
    parse(&text).expect("config parses")
}

fn hash(stocks: &[(&str, &str, u32)]) -> String {
    trial_hash(&cfg_with(stocks), &req(), PARAMS)
}

#[test]
fn a_config_without_stocks_keeps_the_landed_hash() {
    // R-1012 (1)
    assert_eq!(hash(&[]), NONE);
}

#[test]
fn one_stock_changes_the_hash_to_the_registered_value_and_is_repeatable() {
    // R-1012 (2)
    let first = hash(&[("AAA", "320193", 3571)]);
    assert_eq!(first, ONE_AAA);
    assert_ne!(first, NONE);
    assert_eq!(hash(&[("AAA", "320193", 3571)]), first);
}

#[test]
fn the_cik_is_not_hashed() {
    // R-1012 (3)
    assert_eq!(hash(&[("AAA", "0000320193", 3571)]), ONE_AAA);
    assert_eq!(hash(&[("AAA", "1", 3571)]), ONE_AAA);
}

#[test]
fn the_sic_is_hashed() {
    // R-1012 (4)
    assert_eq!(hash(&[("AAA", "320193", 6021)]), ONE_AAA_SIC_6021);
}

#[test]
fn the_stock_symbol_is_hashed() {
    // R-1012 (5)
    assert_eq!(hash(&[("BBB", "320193", 3571)]), ONE_BBB);
}

#[test]
fn two_stocks_hash_in_config_order() {
    // R-1012 (6)
    assert_eq!(
        hash(&[("AAA", "320193", 3571), ("BBB", "789019", 6021)]),
        TWO_AAA_BBB
    );
    assert_eq!(
        hash(&[("BBB", "789019", 6021), ("AAA", "320193", 3571)]),
        TWO_BBB_AAA
    );
}

#[test]
fn the_request_capital_is_not_hashed_with_stocks() {
    // R-1012 (7)
    let mut r = req();
    r.initial_capital = Decimal::new(250_000, 0);
    assert_eq!(
        trial_hash(&cfg_with(&[("AAA", "320193", 3571)]), &r, PARAMS),
        ONE_AAA
    );
}

/// The research fixture of `common::config()` with S1 and S2 named as stocks.
fn stock_fixture() -> Config {
    let mut text = common::SYMBOLS
        .iter()
        .map(|s| {
            format!(
                "[[universe]]\nsymbol = \"{s}\"\nasset_class = \"equity\"\nshortable = true\n\n"
            )
        })
        .collect::<String>();
    text.push_str(
        &[("S1", "1001"), ("S2", "1002")]
            .iter()
            .map(|(s, cik)| {
                format!("[[stocks]]\nsymbol = \"{s}\"\ncik = \"{cik}\"\nsic = 3571\n\n")
            })
            .collect::<String>(),
    );
    text.push_str(
        "[data]\nfeed = \"csv:synth\"\n\n\
         [strategy]\nlookback_months = [1]\nvol_min_obs = 10\nvol_max_obs = 40\n\n\
         [sizing]\nmax_weight = 0.3\n\n\
         [risk]\nmax_order_notional = 1000000\n",
    );
    parse(&text).expect("stock fixture parses")
}

#[test]
fn run_and_record_returns_the_stock_hash_for_the_stock_fixture() {
    // R-1012 (8)
    let clock = FixedClock(common::fetched_at());
    let out = run_and_record(
        &common::store(),
        &stock_fixture(),
        &common::request(),
        &clock,
    )
    .expect("stock run");
    assert_eq!(out.trial_hash, RUN_STOCKS);
}

#[test]
fn run_and_record_returns_the_etf_hash_for_the_etf_config() {
    // R-1012 (8)
    let clock = FixedClock(common::fetched_at());
    let out = run_and_record(
        &common::store(),
        &common::config(),
        &common::request(),
        &clock,
    )
    .expect("etf run");
    assert_eq!(out.trial_hash, RUN_ETF);
}
