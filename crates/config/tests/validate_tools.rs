//! C27 (R-706, D-144, D-147, D-151, D-152, D-179): `parse` checks the
//! `[tools]` ranges of Arch 6.2; each `Invalid` names `tools.<key>`.

use pt_config::config::parse;
use pt_config::error::ConfigError;
use rust_decimal::Decimal;

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

fn with_tools(line: &str) -> String {
    format!("{UNIVERSE}\n[tools]\n{line}\n")
}

fn invalid_naming(line: &str, key: &str) {
    match parse(&with_tools(line)) {
        Err(ConfigError::Invalid(message)) => {
            assert!(
                message.contains(&format!("tools.{key}")),
                "tools.{key} not named in: {message}"
            );
        }
        other => panic!("expected Invalid naming tools.{key} for `{line}`, got {other:?}"),
    }
}

fn parses(line: &str) -> pt_config::config::Config {
    parse(&with_tools(line)).unwrap_or_else(|e| panic!("`{line}` should parse: {e:?}"))
}

#[test]
fn trend_ema_alpha_of_zero_is_invalid() {
    // R-706
    invalid_naming("trend_ema_alpha = 0", "trend_ema_alpha");
}

#[test]
fn trend_ema_alpha_of_one_is_invalid() {
    // R-706
    invalid_naming("trend_ema_alpha = 1", "trend_ema_alpha");
}

#[test]
fn trend_ema_alpha_inside_the_open_interval_parses() {
    // R-706: In (0, 1)
    let cfg = parses("trend_ema_alpha = 0.5");
    assert_eq!(cfg.tools.trend_ema_alpha, Decimal::new(5, 1));
}

#[test]
fn trend_ema_months_of_11_is_invalid_and_12_and_120_parse() {
    // R-706: 12 to 120
    invalid_naming("trend_ema_months = 11", "trend_ema_months");
    assert_eq!(parses("trend_ema_months = 12").tools.trend_ema_months, 12);
    assert_eq!(parses("trend_ema_months = 120").tools.trend_ema_months, 120);
    invalid_naming("trend_ema_months = 121", "trend_ema_months");
}

#[test]
fn pairs_count_of_zero_is_invalid_and_1_and_100_parse() {
    // R-706: 1 to 100
    invalid_naming("pairs_count = 0", "pairs_count");
    assert_eq!(parses("pairs_count = 1").tools.pairs_count, 1);
    assert_eq!(parses("pairs_count = 100").tools.pairs_count, 100);
    invalid_naming("pairs_count = 101", "pairs_count");
}

#[test]
fn pairs_entry_sigmas_of_zero_is_invalid() {
    // R-706: greater than 0
    invalid_naming("pairs_entry_sigmas = 0", "pairs_entry_sigmas");
    let cfg = parses("pairs_entry_sigmas = 0.1");
    assert_eq!(cfg.tools.pairs_entry_sigmas, Decimal::new(1, 1));
}

#[test]
fn sestm_words_per_side_of_zero_is_invalid_and_1_and_500_parse() {
    // R-706: 1 to 500
    invalid_naming("sestm_words_per_side = 0", "sestm_words_per_side");
    assert_eq!(
        parses("sestm_words_per_side = 1")
            .tools
            .sestm_words_per_side,
        1
    );
    assert_eq!(
        parses("sestm_words_per_side = 500")
            .tools
            .sestm_words_per_side,
        500
    );
    invalid_naming("sestm_words_per_side = 501", "sestm_words_per_side");
}

#[test]
fn sestm_kappa_quantile_of_one_is_invalid_and_zero_parses() {
    // R-706: In [0, 1)
    invalid_naming("sestm_kappa_quantile = 1", "sestm_kappa_quantile");
    assert_eq!(
        parses("sestm_kappa_quantile = 0")
            .tools
            .sestm_kappa_quantile,
        Decimal::ZERO
    );
}

#[test]
fn sestm_lambda_of_zero_is_invalid() {
    // R-706: greater than 0
    invalid_naming("sestm_lambda = 0", "sestm_lambda");
}

#[test]
fn sestm_min_articles_of_9_is_invalid_and_10_parses() {
    // R-706: at least 10
    invalid_naming("sestm_min_articles = 9", "sestm_min_articles");
    assert_eq!(
        parses("sestm_min_articles = 10").tools.sestm_min_articles,
        10
    );
}

#[test]
fn sestm_long_short_of_zero_is_invalid_and_1_parses() {
    // R-706: at least 1
    invalid_naming("sestm_long_short = 0", "sestm_long_short");
    assert_eq!(parses("sestm_long_short = 1").tools.sestm_long_short, 1);
}

#[test]
fn bocpd_lambda_below_one_is_invalid_and_one_parses() {
    // R-706 (D-179): 0 and 0.5 are refused, 1 parses
    invalid_naming("bocpd_lambda = 0", "bocpd_lambda");
    invalid_naming("bocpd_lambda = 0.5", "bocpd_lambda");
    assert_eq!(parses("bocpd_lambda = 1").tools.bocpd_lambda, Decimal::ONE);
}

#[test]
fn bocpd_a_of_zero_is_invalid() {
    // R-706: greater than 0
    invalid_naming("bocpd_a = 0", "bocpd_a");
}

#[test]
fn bocpd_b_of_zero_is_invalid() {
    // R-706: greater than 0
    invalid_naming("bocpd_b = 0", "bocpd_b");
}

#[test]
fn doc_max_chars_of_999_is_invalid_and_1000_parses() {
    // R-706: at least 1000
    invalid_naming("doc_max_chars = 999", "doc_max_chars");
    assert_eq!(parses("doc_max_chars = 1000").tools.doc_max_chars, 1000);
}

#[test]
fn the_defaults_parse() {
    // R-706: every default lies inside its range
    assert!(parse(UNIVERSE).is_ok());
}
