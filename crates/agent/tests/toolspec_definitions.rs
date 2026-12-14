//! R-964: `definitions()` returns the eight tool definitions of Arch 6.6 (D-273, D-156, D-131).

use pt_agent::bundle::sha256_hex;
use pt_agent::toolspec::definitions;
use serde_json::{json, Value};

const NAMES: [&str; 8] = [
    "list_strategies",
    "strategy_signals",
    "bars",
    "records",
    "features",
    "regime",
    "vol_state",
    "universe",
];

const DESCRIPTIONS: [&str; 8] = [
    "List the strategy tools of this agent: the id, the kind and whether the tool is allocatable.",
    "Signals of one strategy tool at the decision session. id is an id that list_strategies returns.",
    "The latest adjusted daily bars of one symbol that universe returns, ending at the decision session. sessions is the number of bars.",
    "Stored records of one kind that were available before the decision cut, oldest first. days is the number of days before the cut that the window covers; limit keeps the latest records; entity keeps the records of one entity.",
    "Stored values of one feature of one stock that were available before the decision cut, oldest first. symbol is a symbol of kind stock that universe returns.",
    "Run-length summary of the last 504 daily returns of one symbol that universe returns.",
    "Volatility estimates and volatility scales of one symbol that universe returns, at the decision session.",
    "List the symbols of the universe with the kind of each.",
];

fn entries() -> Vec<Value> {
    match definitions() {
        Value::Array(items) => items,
        other => panic!("definitions() is not an array: {other}"),
    }
}

fn function_of(name: &str) -> Value {
    let entry = entries()
        .into_iter()
        .find(|e| e["function"]["name"] == name)
        .unwrap_or_else(|| panic!("no tool {name}"));
    entry["function"].clone()
}

fn object(properties: Value, required: Value) -> Value {
    json!({
        "type": "object",
        "properties": properties,
        "required": required,
        "additionalProperties": false
    })
}

#[test]
fn definitions_hold_eight_tools_in_order_with_exact_keys() {
    // R-964 (1)
    let items = entries();
    let names: Vec<&str> = items
        .iter()
        .map(|e| e["function"]["name"].as_str().expect("name"))
        .collect();
    assert_eq!(names, NAMES);
    for entry in &items {
        let keys: Vec<&String> = entry.as_object().expect("entry object").keys().collect();
        assert_eq!(keys, ["function", "type"]);
        assert_eq!(entry["type"], "function");
        let inner: Vec<&String> = entry["function"]
            .as_object()
            .expect("function object")
            .keys()
            .collect();
        assert_eq!(inner, ["description", "name", "parameters"]);
    }
}

#[test]
fn definitions_text_has_the_pinned_length_and_digest_and_is_stable() {
    // R-964 (2); edge row: two calls return equal values
    let text = definitions().to_string();
    assert_eq!(text.len(), 2804);
    assert_eq!(
        sha256_hex(&text),
        "41aca55379e250e46c3cccfb35d9f3b2d3d8182dbab1fc7e466981f8638cc1dc"
    );
    assert_eq!(definitions(), definitions());
}

#[test]
fn descriptions_match_byte_for_byte() {
    // R-964 (3)
    for (name, description) in NAMES.iter().zip(DESCRIPTIONS) {
        assert_eq!(function_of(name)["description"], description, "{name}");
    }
}

#[test]
fn tools_without_an_argument_take_empty_properties_and_required() {
    // R-964 (4); edge row: two tools without an argument: `{}` and `[]`
    for name in ["list_strategies", "universe"] {
        assert_eq!(
            function_of(name)["parameters"],
            object(json!({}), json!([])),
            "{name}"
        );
    }
}

#[test]
fn symbol_and_id_tools_take_one_string_argument() {
    // R-964 (5)
    for name in ["regime", "vol_state"] {
        let want = object(json!({"symbol": {"type": "string"}}), json!(["symbol"]));
        assert_eq!(function_of(name)["parameters"], want, "{name}");
    }
    let want = object(json!({"id": {"type": "string"}}), json!(["id"]));
    assert_eq!(function_of("strategy_signals")["parameters"], want);
}

#[test]
fn bars_bounds_sessions_from_1_to_252() {
    // R-964 (6); edge row: the bound 252
    let want = object(
        json!({
            "symbol": {"type": "string"},
            "sessions": {"type": "integer", "minimum": 1, "maximum": 252}
        }),
        json!(["symbol", "sessions"]),
    );
    assert_eq!(function_of("bars")["parameters"], want);
}

#[test]
fn records_bounds_days_365_limit_50_and_entity_length_32_with_pattern() {
    // R-964 (6); edge row: the bounds 365, 50 and the length 32; the pattern text
    let want = object(
        json!({
            "kind": {"type": "string", "enum": ["observation", "filing", "fundamental", "headline", "event"]},
            "entity": {"type": "string", "maxLength": 32, "pattern": "^[A-Za-z0-9._-]*$"},
            "days": {"type": "integer", "minimum": 1, "maximum": 365},
            "limit": {"type": "integer", "minimum": 1, "maximum": 50}
        }),
        json!(["kind", "days", "limit"]),
    );
    assert_eq!(function_of("records")["parameters"], want);
}

#[test]
fn features_names_the_three_feature_enum() {
    // R-964 (6)
    let want = object(
        json!({
            "symbol": {"type": "string"},
            "name": {"type": "string", "enum": ["gpa", "sim_cosine", "sestm_score"]}
        }),
        json!(["symbol", "name"]),
    );
    assert_eq!(function_of("features")["parameters"], want);
}

#[test]
fn definitions_text_is_ascii() {
    // R-964 edge row: the text is ASCII
    assert!(definitions().to_string().is_ascii());
}
