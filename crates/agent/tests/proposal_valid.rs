//! R-747: `proposal::parse` accepts exactly the schema of Arch 6.9 (D-157, S154-X27).

use pt_agent::error::AgentError;
use pt_agent::proposal::{from_json, parse, to_json, Allocation};
use rust_decimal::Decimal;
use std::collections::{BTreeMap, BTreeSet};

fn dec(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

fn allocatable() -> BTreeSet<String> {
    ["tsmom-v1", "bh-volscaled-v1"]
        .iter()
        .map(|s| (*s).to_string())
        .collect()
}

fn expected(tsmom: &str, bh: &str, cash: &str) -> Allocation {
    Allocation {
        weights: BTreeMap::from([
            ("bh-volscaled-v1".to_string(), dec(bh)),
            ("tsmom-v1".to_string(), dec(tsmom)),
        ]),
        cash: dec(cash),
    }
}

fn parsed(text: &str) -> Allocation {
    parse(text, &allocatable()).expect("a valid proposal")
}

#[test]
fn string_values_give_the_weights_and_cash_with_omitted_ids_at_zero() {
    let a = parsed(r#"{"allocation":{"tsmom-v1":"0.6"},"cash":"0.4"}"#);
    assert_eq!(a.weights.len(), 2);
    assert_eq!(a.weights["tsmom-v1"], dec("0.6"));
    assert_eq!(a.weights["bh-volscaled-v1"], Decimal::ZERO);
    assert_eq!(a.cash, dec("0.4"));
    assert_eq!(a, expected("0.6", "0", "0.4"));
}

#[test]
fn numbers_in_place_of_strings_are_accepted() {
    let a = parsed(r#"{"allocation":{"tsmom-v1":0.6,"bh-volscaled-v1":0.1},"cash":0.3}"#);
    assert_eq!(a, expected("0.6", "0.1", "0.3"));
}

#[test]
fn surrounding_white_space_is_ignored() {
    let a = parsed("  \n\t{\"allocation\":{\"tsmom-v1\":\"0.6\"},\"cash\":\"0.4\"}\r\n ");
    assert_eq!(a, expected("0.6", "0", "0.4"));
}

#[test]
fn an_empty_allocation_is_all_cash() {
    let a = parsed(r#"{"allocation":{},"cash":"1"}"#);
    assert_eq!(a, expected("0", "0", "1"));
}

#[test]
fn an_empty_allocatable_set_accepts_only_the_empty_allocation() {
    let none = BTreeSet::new();
    let a = parse(r#"{"allocation":{},"cash":"1"}"#, &none).expect("all cash");
    assert_eq!(
        a,
        Allocation {
            weights: BTreeMap::new(),
            cash: Decimal::ONE
        }
    );
}

#[test]
fn four_decimals_zero_and_one_are_accepted() {
    let a = parsed(r#"{"allocation":{"tsmom-v1":"0.1234","bh-volscaled-v1":"0.8766"},"cash":"0"}"#);
    assert_eq!(a, expected("0.1234", "0.8766", "0"));
    let b = parsed(r#"{"allocation":{"tsmom-v1":1},"cash":0}"#);
    assert_eq!(b, expected("1", "0", "0"));
}

#[test]
fn to_json_then_from_json_returns_the_same_value() {
    for a in [
        expected("0.6", "0", "0.4"),
        expected("0.1234", "0.8766", "0"),
        Allocation {
            weights: BTreeMap::new(),
            cash: Decimal::ONE,
        },
    ] {
        assert_eq!(from_json(&to_json(&a)), Ok(a));
    }
}

#[test]
fn a_byte_order_mark_is_not_white_space() {
    let text = "\u{feff}{\"allocation\":{},\"cash\":\"1\"}";
    assert_eq!(
        parse(text, &allocatable()),
        Err(AgentError::Proposal("not_json".to_string()))
    );
}

#[test]
fn a_weight_above_one_is_refused_even_when_the_sum_is_one() {
    let text = r#"{"allocation":{"tsmom-v1":"1.5"},"cash":"-0.5"}"#;
    assert_eq!(
        parse(text, &allocatable()),
        Err(AgentError::Proposal("out_of_range".to_string()))
    );
}
