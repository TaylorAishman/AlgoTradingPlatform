//! R-1006: `tool_context` refuses a symbol that `Symbol::new` refuses and keeps the risk-free
//! symbol out of `etfs`, `stocks` and `financial` (D-319, D-140).

use std::collections::BTreeSet;
use std::sync::Arc;

use chrono::NaiveDate;
use pt_agent::context::tool_context;
use pt_agent::error::AgentError;
use pt_calendar::calendar::TradingCalendar;
use pt_config::config::{parse, Config};
use pt_core::types::Symbol;

const CONFIG: &str = "\
[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"JPM\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[stocks]]\nsymbol = \"AAPL\"\ncik = \"1234\"\nsic = 3571\n\n\
[[stocks]]\nsymbol = \"JPM\"\ncik = \"1234\"\nsic = 6021\n\n\
[strategy]\nrisk_free_symbol = \"BIL\"\nlookback_months = [1, 3]\n\
vol_com_days = 45\nvol_annualization = 252\nvol_min_obs = 30\nvol_max_obs = 400\n";

fn calendar() -> Arc<TradingCalendar> {
    let day = NaiveDate::from_ymd_opt(2024, 3, 27).expect("a date");
    Arc::new(TradingCalendar::new(vec![day]).expect("ascending"))
}

fn config() -> Config {
    parse(CONFIG).expect("the config parses")
}

fn set(symbols: &[&str]) -> BTreeSet<Symbol> {
    symbols
        .iter()
        .map(|s| Symbol::new(s).expect("a symbol"))
        .collect()
}

// R-1006 (1)
#[test]
fn lower_case_universe_symbol_is_invalid() {
    let mut cfg = config();
    cfg.universe[0].symbol = "spy".to_string();
    let result = tool_context(&cfg, calendar());
    assert!(matches!(result, Err(AgentError::Invalid(_))));
}

// R-1006 (1)
#[test]
fn lower_case_risk_free_symbol_is_invalid() {
    let mut cfg = config();
    cfg.strategy.risk_free_symbol = "bil".to_string();
    let result = tool_context(&cfg, calendar());
    assert!(matches!(result, Err(AgentError::Invalid(_))));
}

// R-1006 (2)
#[test]
fn risk_free_symbol_is_in_no_set_and_etfs_and_stocks_partition_the_universe() {
    let ctx = tool_context(&config(), calendar()).expect("a context");
    let bil = Symbol::new("BIL").expect("a symbol");
    assert_eq!(ctx.risk_free, bil);
    assert!(!ctx.etfs.contains(&bil));
    assert!(!ctx.stocks.contains(&bil));
    assert!(!ctx.financial.contains(&bil));
    assert_eq!(ctx.etfs.intersection(&ctx.stocks).count(), 0);
    let together: BTreeSet<Symbol> = ctx.etfs.union(&ctx.stocks).cloned().collect();
    assert_eq!(together, set(&["AAPL", "JPM", "SPY", "TLT"]));
    assert_eq!(ctx.financial, set(&["JPM"]));
}
