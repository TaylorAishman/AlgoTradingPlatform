//! R-966: `parse_call` refuses with the reasons of Arch 6.6 "Tool calls, exact", in its order of
//! checks, and reads numbers, repeated keys and the empty entity as that table states
//! (D-274, D-272, S157-X09, D-156; research-llm-agents-eval card).

use std::collections::BTreeSet;

use pt_agent::error::AgentError;
use pt_agent::toolspec::{definitions, parse_call, ToolCall, ToolLimits};
use pt_core::types::Symbol;
use pt_store::pit::RecordKind;

const NOT_OBJECT: &str = "arguments are not a JSON object";
const NOT_UNIVERSE: &str = "symbol is not in the universe";
const SESSIONS: &str = "sessions must be an integer from 1 to 252";
const DAYS: &str = "days must be an integer from 1 to 365";
const LIMIT: &str = "limit must be an integer from 1 to 50";
const ENTITY: &str = "entity must be at most 32 characters of A-Z a-z 0-9 . _ -";
const KIND: &str = "kind is not a readable record kind";

fn set(names: &[&str]) -> BTreeSet<Symbol> {
    names
        .iter()
        .map(|n| Symbol::new(n).expect("symbol"))
        .collect()
}

fn parse(name: &str, args: &str) -> Result<ToolCall, AgentError> {
    let tools = vec!["tsmom-v1".to_string()];
    let symbols = set(&["AAPL", "SPY"]);
    let stocks = set(&["AAPL"]);
    parse_call(
        name,
        args,
        &ToolLimits {
            tools: &tools,
            symbols: &symbols,
            stocks: &stocks,
        },
    )
}

fn reason_of(name: &str, args: &str) -> String {
    match parse(name, args) {
        Err(AgentError::Tool(got)) => got,
        Err(other) => panic!("{name} {args}: wrong variant {other:?}"),
        Ok(call) => panic!("{name} {args} was accepted as {call:?}"),
    }
}

/// Every `(name, arguments)` of `cases` is refused with exactly `reason`.
fn all_refused(cases: &[(&str, &str)], reason: &str) {
    for (name, args) in cases {
        assert_eq!(reason_of(name, args), reason, "{name} {args}");
    }
}

fn ok(name: &str, args: &str) -> ToolCall {
    parse(name, args).unwrap_or_else(|e| panic!("{name} {args} refused: {e:?}"))
}

/// Arguments of a `records` call: `{"kind":"headline",` then `rest` and `}`.
fn h(rest: &str) -> String {
    format!(r#"{{"kind":"headline",{rest}}}"#)
}

#[test]
fn arguments_that_are_no_json_object_are_refused() {
    // R-966 (1)
    for text in ["not json", "", "[]", "5", "null", r#""{}""#] {
        assert_eq!(reason_of("bars", text), NOT_OBJECT, "{text:?}");
    }
}

#[test]
fn unknown_tool_names_are_refused_with_their_display_text() {
    // R-966 (1)
    for name in ["submit_order", "Bars", ""] {
        assert_eq!(reason_of(name, "{}"), "unknown tool", "{name:?}");
    }
    let err = parse("submit_order", "{}").expect_err("refused");
    assert_eq!(err.to_string(), "tool call refused: unknown tool");
}

#[test]
fn a_missing_key_is_named() {
    // R-966 (2)
    let cases = [
        ("bars", "{}", "symbol"),
        ("bars", r#"{"symbol":"SPY"}"#, "sessions"),
        ("strategy_signals", "{}", "id"),
        ("records", r#"{"days":7,"limit":5}"#, "kind"),
        ("records", r#"{"kind":"headline","limit":5}"#, "days"),
        ("records", r#"{"kind":"headline","days":7}"#, "limit"),
        ("features", r#"{"name":"gpa"}"#, "symbol"),
        ("features", r#"{"symbol":"AAPL"}"#, "name"),
        ("regime", "{}", "symbol"),
        ("vol_state", "{}", "symbol"),
    ];
    for (name, args, key) in cases {
        assert_eq!(
            reason_of(name, args),
            format!("missing argument {key}"),
            "{name} {args}"
        );
    }
}

#[test]
fn an_unknown_key_is_refused() {
    // R-966 (2)
    all_refused(
        &[
            ("universe", r#"{"x":1}"#),
            ("list_strategies", r#"{"x":1}"#),
            ("bars", r#"{"symbol":"SPY","sessions":5,"secret":1}"#),
        ],
        "unknown argument",
    );
}

#[test]
fn a_value_of_the_wrong_type_names_its_key() {
    // R-966 (3)
    let cases = [
        ("bars", r#"{"symbol":5,"sessions":5}"#, "symbol"),
        ("regime", r#"{"symbol":null}"#, "symbol"),
        ("strategy_signals", r#"{"id":["tsmom-v1"]}"#, "id"),
        ("records", r#"{"kind":5,"days":7,"limit":5}"#, "kind"),
        ("features", r#"{"symbol":"AAPL","name":5}"#, "name"),
    ];
    for (name, args, key) in cases {
        assert_eq!(
            reason_of(name, args),
            format!("{key} must be a string"),
            "{name} {args}"
        );
    }
    for entity in ["null", "5", r#"["a"]"#] {
        let args = h(&format!(r#""entity":{entity},"days":7,"limit":5"#));
        assert_eq!(
            reason_of("records", &args),
            "entity must be a string",
            "{args}"
        );
    }
}

#[test]
fn sessions_must_be_an_exact_integer_from_1_to_252() {
    // R-966 (4)
    for value in [
        "0",
        "253",
        "-1",
        "5.0",
        "5.5",
        "1e1",
        r#""5""#,
        "4294967296",
        "true",
        "null",
    ] {
        let args = format!(r#"{{"symbol":"SPY","sessions":{value}}}"#);
        assert_eq!(reason_of("bars", &args), SESSIONS, "{args}");
    }
}

#[test]
fn days_and_limit_must_be_exact_integers_in_bounds() {
    // R-966 (4)
    for days in ["0", "366", "7.0"] {
        let args = h(&format!(r#""days":{days},"limit":5"#));
        assert_eq!(reason_of("records", &args), DAYS, "{args}");
    }
    for limit in ["0", "51", "5.0"] {
        let args = h(&format!(r#""days":7,"limit":{limit}"#));
        assert_eq!(reason_of("records", &args), LIMIT, "{args}");
    }
}

#[test]
fn values_outside_their_sets_are_refused_with_their_reason() {
    // R-966 (5)
    for id in ["erc-v1", "", "TSMOM-V1"] {
        let args = format!(r#"{{"id":"{id}"}}"#);
        assert_eq!(
            reason_of("strategy_signals", &args),
            "id is not a configured strategy tool",
            "{args}"
        );
    }
    for symbol in ["QQQ", "spy", "", "SPY "] {
        let args = format!(r#"{{"symbol":"{symbol}"}}"#);
        assert_eq!(reason_of("regime", &args), NOT_UNIVERSE, "{args}");
    }
    for kind in ["document", "bogus", "Headline", ""] {
        let args = format!(r#"{{"kind":"{kind}","days":7,"limit":5}}"#);
        assert_eq!(reason_of("records", &args), KIND, "{args}");
    }
    for name in ["close", "GPA", "sestm", ""] {
        let args = format!(r#"{{"symbol":"AAPL","name":"{name}"}}"#);
        assert_eq!(
            reason_of("features", &args),
            "name is not a known feature",
            "{args}"
        );
    }
    assert_eq!(
        reason_of("features", r#"{"symbol":"SPY","name":"gpa"}"#),
        "symbol is not a stock"
    );
}

#[test]
fn an_entity_outside_its_alphabet_or_length_is_refused() {
    // R-966 (5): 33 characters, a space, a quote, a non-ASCII letter, a line feed
    let long = "A".repeat(33);
    for entity in [long.as_str(), "a b", "x'; DROP", "é", r"a\nb"] {
        let args = h(&format!(r#""entity":"{entity}","days":7,"limit":5"#));
        assert_eq!(reason_of("records", &args), ENTITY, "{args}");
    }
}

#[test]
fn checks_run_in_the_order_of_the_table() {
    // R-966 (6)
    let cases = [
        ("submit_order", "not json", NOT_OBJECT),
        ("submit_order", r#"{"x":1}"#, "unknown tool"),
        ("bars", r#"{"x":1}"#, "missing argument symbol"),
        (
            "bars",
            r#"{"symbol":"QQQ","x":1}"#,
            "missing argument sessions",
        ),
        (
            "bars",
            r#"{"symbol":"QQQ","sessions":0,"x":1}"#,
            "unknown argument",
        ),
        ("bars", r#"{"symbol":"QQQ","sessions":0}"#, NOT_UNIVERSE),
        ("bars", r#"{"symbol":"SPY","sessions":0}"#, SESSIONS),
        (
            "records",
            r#"{"kind":"document","entity":"a b","days":0,"limit":0}"#,
            KIND,
        ),
        (
            "features",
            r#"{"symbol":"QQQ","name":"close"}"#,
            NOT_UNIVERSE,
        ),
    ];
    for (name, args, reason) in cases {
        assert_eq!(reason_of(name, args), reason, "{name} {args}");
    }
    let records = [
        (h(r#""entity":"a b","days":0,"limit":0"#), ENTITY),
        (h(r#""days":0,"limit":0"#), DAYS),
        (h(r#""days":7,"limit":0"#), LIMIT),
    ];
    for (args, reason) in records {
        assert_eq!(reason_of("records", &args), reason, "{args}");
    }
}

#[test]
fn features_parses_each_known_name() {
    // R-966 (7)
    for name in ["gpa", "sim_cosine", "sestm_score"] {
        let args = format!(r#"{{"symbol":"AAPL","name":"{name}"}}"#);
        let ToolCall::Features { symbol, name: got } = ok("features", &args) else {
            panic!("not Features: {args}");
        };
        assert_eq!(symbol.as_str(), "AAPL");
        assert_eq!(got.as_str(), name);
    }
}

#[test]
fn records_accepts_each_kind_and_the_empty_entity_at_the_upper_bounds() {
    // R-966 (7)
    let kinds = [
        ("observation", RecordKind::Observation),
        ("filing", RecordKind::Filing),
        ("fundamental", RecordKind::Fundamental),
        ("headline", RecordKind::Headline),
        ("event", RecordKind::Event),
    ];
    for (text, kind) in kinds {
        let args = format!(r#"{{"kind":"{text}","entity":"","days":365,"limit":50}}"#);
        assert_eq!(
            ok("records", &args),
            ToolCall::Records {
                kind,
                entity: Some(String::new()),
                days: 365,
                limit: 50
            },
            "{args}"
        );
    }
}

#[test]
fn a_repeated_key_takes_its_last_value() {
    // R-966 (7)
    let call = ok(
        "bars",
        r#"{"symbol":"QQQ","symbol":"SPY","sessions":9,"sessions":5}"#,
    );
    assert_eq!(
        call,
        ToolCall::Bars {
            symbol: Symbol::new("SPY").expect("symbol"),
            sessions: 5
        }
    );
    assert_eq!(
        reason_of("bars", r#"{"symbol":"SPY","symbol":"QQQ","sessions":5}"#),
        NOT_UNIVERSE
    );
}

#[test]
fn white_space_of_json_is_accepted() {
    // R-966 (7)
    let call = ok("regime", " {\n\"symbol\" : \"SPY\" } ");
    assert_eq!(
        call,
        ToolCall::Regime {
            symbol: Symbol::new("SPY").expect("symbol")
        }
    );
}

#[test]
fn every_definition_is_parsed_by_its_required_list() {
    // R-966 (8)
    let defs = definitions();
    let entries = defs.as_array().expect("array");
    assert_eq!(entries.len(), 8);
    for entry in entries {
        let function = &entry["function"];
        let name = function["name"].as_str().expect("name");
        let required = function["parameters"]["required"]
            .as_array()
            .expect("required");
        match required.first() {
            None => assert!(parse(name, "{}").is_ok(), "{name}"),
            Some(first) => assert_eq!(
                reason_of(name, "{}"),
                format!("missing argument {}", first.as_str().expect("key")),
                "{name}"
            ),
        }
    }
}

#[test]
fn the_call_and_limit_types_keep_their_derives() {
    // R-966 (9)
    fn call_traits<T: std::fmt::Debug + Clone + PartialEq>() {}
    fn limit_traits<T: std::fmt::Debug + Clone + Copy>() {}
    call_traits::<ToolCall>();
    limit_traits::<ToolLimits>();
}
