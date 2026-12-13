//! R-740: the agent ID of an agent specification (D-128, S155-D06).

use pt_agent::agent_id::{agent_id, AgentSpec};
use rust_decimal::Decimal;
use std::collections::HashSet;

struct Fields {
    model: String,
    weights: String,
    prompt: String,
    version: u32,
    tools: Vec<String>,
    temperature: Decimal,
    seeds: Vec<i64>,
    max_tokens: u32,
    max_calls: u32,
}

fn dec(text: &str) -> Decimal {
    text.parse().expect("a decimal")
}

fn names(list: &[&str]) -> Vec<String> {
    list.iter().map(|s| (*s).to_string()).collect()
}

fn base() -> Fields {
    Fields {
        model: "local-model".to_string(),
        weights: "a".repeat(64),
        prompt: "b".repeat(64),
        version: 1,
        tools: names(&["prices", "news"]),
        temperature: dec("0.7"),
        seeds: vec![1, 2, 3],
        max_tokens: 512,
        max_calls: 8,
    }
}

fn id(f: &Fields) -> String {
    agent_id(&AgentSpec {
        model_name: &f.model,
        weights_sha256: &f.weights,
        prompt_sha256: &f.prompt,
        bundle_version: f.version,
        tools: &f.tools,
        temperature: f.temperature,
        seeds: &f.seeds,
        max_tokens: f.max_tokens,
        max_tool_calls: f.max_calls,
    })
}

fn assert_shape(id: &str) {
    let hex = id.strip_prefix("agent-").expect("prefix agent-");
    assert_eq!(hex.len(), 16, "{id}");
    assert!(
        hex.chars().all(|c| matches!(c, '0'..='9' | 'a'..='f')),
        "{id}"
    );
}

#[test]
fn equal_specs_give_equal_ids_of_the_stated_shape() {
    let first = id(&base());
    assert_shape(&first);
    assert_eq!(first, id(&base()));
}

#[test]
fn every_field_changes_the_id() {
    let variants = [
        Fields {
            model: "other".to_string(),
            ..base()
        },
        Fields {
            weights: "c".repeat(64),
            ..base()
        },
        Fields {
            prompt: "d".repeat(64),
            ..base()
        },
        Fields {
            version: 2,
            ..base()
        },
        Fields {
            tools: names(&["prices", "filings"]),
            ..base()
        },
        Fields {
            tools: names(&["prices"]),
            ..base()
        },
        Fields {
            temperature: dec("0.8"),
            ..base()
        },
        Fields {
            seeds: vec![1, 2, 4],
            ..base()
        },
        Fields {
            seeds: vec![1, 2],
            ..base()
        },
        Fields {
            max_tokens: 513,
            ..base()
        },
        Fields {
            max_calls: 9,
            ..base()
        },
    ];
    let mut seen = HashSet::from([id(&base())]);
    for v in &variants {
        let changed = id(v);
        assert_shape(&changed);
        assert!(seen.insert(changed), "an ID repeats");
    }
}

#[test]
fn tool_order_does_not_change_the_id() {
    let swapped = Fields {
        tools: names(&["news", "prices"]),
        ..base()
    };
    assert_eq!(id(&swapped), id(&base()));
}

#[test]
fn seed_order_changes_the_id() {
    let swapped = Fields {
        seeds: vec![3, 2, 1],
        ..base()
    };
    assert_ne!(id(&swapped), id(&base()));
}

#[test]
fn equal_temperatures_written_differently_give_equal_ids() {
    let long = Fields {
        temperature: dec("0.70"),
        ..base()
    };
    assert_eq!(id(&long), id(&base()));
}

#[test]
fn close_temperatures_give_different_ids() {
    let close = Fields {
        temperature: dec("0.71"),
        ..base()
    };
    assert_ne!(id(&close), id(&base()));
}

#[test]
fn an_empty_tool_list_gives_an_id() {
    let empty = Fields {
        tools: Vec::new(),
        ..base()
    };
    let first = id(&empty);
    assert_shape(&first);
    assert_eq!(first, id(&empty));
    assert_ne!(first, id(&base()));
}

#[test]
fn a_tool_name_with_a_comma_cannot_forge_another_list() {
    let split = Fields {
        tools: names(&["a", "b"]),
        ..base()
    };
    let forged = Fields {
        tools: names(&["a,b"]),
        ..base()
    };
    assert_ne!(id(&forged), id(&split));
}
