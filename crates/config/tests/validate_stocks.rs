//! C24 (R-703, D-138): `parse` rejects a `[[stocks]]` entry whose symbol is
//! not in the universe, whose `cik` is not 1 to 10 digits, whose `sic` is
//! outside 0 to 9999, or that repeats a symbol; the text names `stocks`.

use pt_config::config::parse;
use pt_config::error::ConfigError;

const UNIVERSE: &str = "[[universe]]\nsymbol = \"AAPL\"\nasset_class = \"equity\"\nshortable = true\n\n[[universe]]\nsymbol = \"MSFT\"\nasset_class = \"equity\"\nshortable = true\n\n";

fn stock(symbol: &str, cik: &str, sic: &str) -> String {
    format!("[[stocks]]\nsymbol = \"{symbol}\"\ncik = \"{cik}\"\nsic = {sic}\n\n")
}

fn assert_stocks_invalid(stocks: &str) {
    let t = format!("{UNIVERSE}{stocks}");
    match parse(&t) {
        Err(ConfigError::Invalid(m)) => {
            assert!(m.contains("stocks"), "text lacks stocks: {m}");
        }
        other => panic!("expected Invalid naming stocks, got {other:?}"),
    }
}

fn assert_parses(stocks: &str) {
    let t = format!("{UNIVERSE}{stocks}");
    parse(&t).expect("stocks entry parses");
}

#[test]
fn valid_stock_in_universe_parses() {
    // R-703
    let t = format!("{UNIVERSE}{}", stock("AAPL", "0000320193", "3571"));
    let cfg = parse(&t).expect("valid stock parses");
    assert_eq!(cfg.stocks.len(), 1);
    assert_eq!(cfg.stocks[0].symbol, "AAPL");
    assert_eq!(cfg.stocks[0].cik, "0000320193");
    assert_eq!(cfg.stocks[0].sic, 3571);
}

#[test]
fn symbol_outside_universe_is_refused() {
    // R-703
    assert_stocks_invalid(&stock("NVDA", "0000320193", "3571"));
}

#[test]
fn cik_with_letter_is_refused() {
    // R-703
    assert_stocks_invalid(&stock("AAPL", "12a", "3571"));
}

#[test]
fn empty_cik_is_refused() {
    // R-703
    assert_stocks_invalid(&stock("AAPL", "", "3571"));
}

#[test]
fn eleven_digit_cik_is_refused() {
    // R-703
    assert_stocks_invalid(&stock("AAPL", "12345678901", "3571"));
}

#[test]
fn ten_digit_and_one_digit_cik_parse() {
    // R-703 edge: 10 digits accepted
    assert_parses(&stock("AAPL", "1234567890", "3571"));
    assert_parses(&stock("AAPL", "1", "3571"));
}

#[test]
fn sic_10000_is_refused() {
    // R-703
    assert_stocks_invalid(&stock("AAPL", "0000320193", "10000"));
}

#[test]
fn sic_9999_and_zero_parse() {
    // R-703 edge: 9999 accepted; range is 0 to 9999
    assert_parses(&stock("AAPL", "0000320193", "9999"));
    assert_parses(&stock("AAPL", "0000320193", "0"));
}

#[test]
fn repeated_symbol_is_refused() {
    // R-703
    let both = format!(
        "{}{}",
        stock("AAPL", "0000320193", "3571"),
        stock("AAPL", "0000320193", "3571")
    );
    assert_stocks_invalid(&both);
}

#[test]
fn two_distinct_symbols_parse() {
    // R-703
    let both = format!(
        "{}{}",
        stock("AAPL", "0000320193", "3571"),
        stock("MSFT", "0000789019", "7372")
    );
    let cfg = parse(&format!("{UNIVERSE}{both}")).expect("two stocks parse");
    assert_eq!(cfg.stocks.len(), 2);
}
