//! R-826: `tool_context` maps the config to the tool context of the registry (D-140, D-138):
//! `etfs` and `stocks` split the universe, `financial` holds the stocks with SIC 6000 to 6999,
//! and the strategy and `[tools]` settings carry over.

use std::collections::BTreeSet;
use std::sync::Arc;

use chrono::NaiveDate;
use pt_agent::context::tool_context;
use pt_calendar::calendar::TradingCalendar;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;

/// Integer settings convert to `f64` exactly and `0.2` is the nearest `f64` of the decimal, so
/// 1e-12 is far tighter than any rounding the mapping may add.
const TOL: f64 = 1e-12;

const STRATEGY: &str = "[strategy]\nrisk_free_symbol = \"BIL\"\nlookback_months = [1, 3]\n\
vol_com_days = 45\nvol_annualization = 252\nvol_min_obs = 30\nvol_max_obs = 400\n\n";

fn day(y: i32, m: u32, d: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, d).expect("a date")
}

fn calendar() -> Arc<TradingCalendar> {
    Arc::new(TradingCalendar::new(vec![day(2024, 3, 27), day(2024, 3, 28)]).expect("ascending"))
}

fn config(symbols: &[&str], stocks: &[(&str, u32)], tail: &str) -> Config {
    let universe: String = symbols
        .iter()
        .map(|s| {
            format!(
                "[[universe]]\nsymbol = \"{s}\"\nasset_class = \"equity\"\nshortable = true\n\n"
            )
        })
        .collect();
    let stocks: String = stocks
        .iter()
        .map(|(s, sic)| format!("[[stocks]]\nsymbol = \"{s}\"\ncik = \"1234\"\nsic = {sic}\n\n"))
        .collect();
    parse(&format!("{universe}{stocks}{STRATEGY}{tail}")).expect("the config parses")
}

fn set(symbols: &[&str]) -> BTreeSet<Symbol> {
    symbols
        .iter()
        .map(|s| Symbol::new(s).expect("a symbol"))
        .collect()
}

fn example() -> Config {
    config(
        &["SPY", "TLT", "AAPL", "JPM"],
        &[("AAPL", 3571), ("JPM", 6021)],
        "[tools]\npairs_count = 7\n",
    )
}

fn financial_of(sics: &[(&str, u32)]) -> BTreeSet<Symbol> {
    let symbols: Vec<&str> = sics.iter().map(|(s, _)| *s).collect();
    let ctx = tool_context(&config(&symbols, sics, ""), calendar()).expect("a context");
    ctx.financial
}

#[test]
fn universe_splits_into_etfs_stocks_and_financial() {
    let ctx = tool_context(&example(), calendar()).expect("a context");
    assert_eq!(ctx.etfs, set(&["SPY", "TLT"]));
    assert_eq!(ctx.stocks, set(&["AAPL", "JPM"]));
    assert_eq!(ctx.financial, set(&["JPM"]));
}

#[test]
fn strategy_settings_carry_over() {
    let ctx = tool_context(&example(), calendar()).expect("a context");
    assert_eq!(ctx.risk_free, Symbol::new("BIL").expect("a symbol"));
    assert_eq!(ctx.tsmom_lookbacks, vec![1, 3]);
    assert!((ctx.vol.com_days - 45.0).abs() <= TOL);
    assert!((ctx.vol.annualization - 252.0).abs() <= TOL);
    assert_eq!(ctx.vol.min_obs, 30);
    assert_eq!(ctx.vol.max_obs, 400);
}

#[test]
fn pairs_count_is_taken_and_other_params_hold_the_tools_defaults() {
    let ctx = tool_context(&example(), calendar()).expect("a context");
    assert_eq!(ctx.params.pairs_count, 7);
    assert!((ctx.params.trend_ema_alpha - 0.2).abs() <= TOL);
    assert_eq!(ctx.params.trend_ema_months, 36);
    assert!((ctx.params.pairs_entry_sigmas - 2.0).abs() <= TOL);
    assert_eq!(ctx.params.sestm_long_short, 50);
}

#[test]
fn calendar_is_the_one_given() {
    let ctx = tool_context(&example(), calendar()).expect("a context");
    assert!(ctx.calendar.is_session(day(2024, 3, 27)));
    assert!(!ctx.calendar.is_session(day(2024, 3, 26)));
}

#[test]
fn sic_5999_and_7000_are_not_financial() {
    assert_eq!(
        financial_of(&[("AAPL", 5999), ("MSFT", 7000)]),
        BTreeSet::new()
    );
}

#[test]
fn sic_6000_and_6999_are_financial() {
    assert_eq!(
        financial_of(&[("AAPL", 6000), ("MSFT", 6999), ("NVDA", 5999)]),
        set(&["AAPL", "MSFT"])
    );
}

#[test]
fn universe_without_stocks_has_only_etfs() {
    let ctx = tool_context(&config(&["SPY", "TLT"], &[], ""), calendar()).expect("a context");
    assert_eq!(ctx.etfs, set(&["SPY", "TLT"]));
    assert_eq!(ctx.stocks, BTreeSet::new());
    assert_eq!(ctx.financial, BTreeSet::new());
}
