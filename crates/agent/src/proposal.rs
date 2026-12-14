//! Parsing and serialization of a proposed allocation.

use crate::error::ProposalError;
use rust_decimal::Decimal;
use serde::de::{Deserialize, Deserializer, MapAccess, Visitor};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

/// At most this many decimal places in a normalised weight or `cash` (6.9, R-952).
const MAX_DECIMALS: u32 = 4;

/// A proposed allocation: a weight for every allocatable strategy ID and the cash fraction.
#[derive(Debug, Clone, PartialEq)]
pub struct Allocation {
    pub weights: BTreeMap<String, Decimal>,
    pub cash: Decimal,
}

/// Parses the final model output against the schema of 6.9. Every allocatable ID is in
/// `weights`; an omitted one is 0. A refusal is `AgentError::Proposal(<reason>)`.
pub fn parse(text: &str, allocatable: &BTreeSet<String>) -> Result<Allocation, ProposalError> {
    read(text, Some(allocatable))
}

/// The stored text of an allocation: `{"allocation":{<id>:"<decimal>",...},"cash":"<decimal>"}`
/// with keys in byte order and no white space. Every weight is written, zeros included.
pub fn to_json(a: &Allocation) -> String {
    let weights: serde_json::Map<String, Value> = a
        .weights
        .iter()
        .map(|(id, w)| (id.clone(), Value::String(w.to_string())))
        .collect();
    let mut top = serde_json::Map::new();
    top.insert("allocation".to_string(), Value::Object(weights));
    top.insert("cash".to_string(), Value::String(a.cash.to_string()));
    Value::Object(top).to_string()
}

/// Reads the text written by `to_json`: the schema of 6.9 with the written IDs as the
/// allocatable set.
pub fn from_json(s: &str) -> Result<Allocation, ProposalError> {
    read(s, None)
}

fn refuse(reason: &str) -> ProposalError {
    ProposalError::Proposal(reason.to_string())
}

/// A value of the top-level object. `allocation` keeps its entries in order, repeats included,
/// so a duplicate key can be found.
enum Field {
    Allocation(Vec<(String, Value)>),
    Cash(Value),
    Other,
}

/// The entries of the top-level object, in order, repeats included.
struct Top(Vec<(String, Field)>);

/// The entries of the `allocation` object, in order, repeats included.
struct Entries(Vec<(String, Value)>);

struct TopVisitor;
struct EntriesVisitor;

impl<'de> Visitor<'de> for TopVisitor {
    type Value = Top;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Top, A::Error> {
        let mut fields = Vec::new();
        while let Some(key) = map.next_key::<String>()? {
            if key == "allocation" {
                let entries: Entries = map.next_value()?;
                fields.push((key, Field::Allocation(entries.0)));
            } else if key == "cash" {
                let value: Value = map.next_value()?;
                fields.push((key, Field::Cash(value)));
            } else {
                map.next_value::<serde::de::IgnoredAny>()?;
                fields.push((key, Field::Other));
            }
        }
        Ok(Top(fields))
    }
}

impl<'de> Visitor<'de> for EntriesVisitor {
    type Value = Entries;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("a JSON object")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<Entries, A::Error> {
        let mut entries = Vec::new();
        while let Some((key, value)) = map.next_entry::<String, Value>()? {
            entries.push((key, value));
        }
        Ok(Entries(entries))
    }
}

impl<'de> Deserialize<'de> for Top {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Top, D::Error> {
        d.deserialize_map(TopVisitor)
    }
}

impl<'de> Deserialize<'de> for Entries {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Entries, D::Error> {
        d.deserialize_map(EntriesVisitor)
    }
}

/// The checks of 6.9 in this order: `not_json`, `duplicate_key`, `unknown_key`, `missing_cash`,
/// `unknown_strategy`, then per value `out_of_range` and `too_many_decimals`, then `sum_not_one`.
/// `allocatable` of `None` accepts every ID of the allocation (the stored form).
fn read(text: &str, allocatable: Option<&BTreeSet<String>>) -> Result<Allocation, ProposalError> {
    let top: Top = serde_json::from_str(text.trim()).map_err(|_| refuse("not_json"))?;

    let mut seen = BTreeSet::new();
    let mut allocation = None;
    let mut cash_value = None;
    for (key, field) in top.0 {
        if !seen.insert(key.clone()) {
            return Err(refuse("duplicate_key"));
        }
        match (key.as_str(), field) {
            ("allocation", Field::Allocation(entries)) => allocation = Some(entries),
            ("cash", Field::Cash(value)) => cash_value = Some(value),
            _ => return Err(refuse("unknown_key")),
        }
    }
    let Some(entries) = allocation else {
        return Err(refuse("not_json"));
    };
    let mut ids = BTreeSet::new();
    for (id, _) in &entries {
        if !ids.insert(id.clone()) {
            return Err(refuse("duplicate_key"));
        }
    }
    let Some(cash_value) = cash_value else {
        return Err(refuse("missing_cash"));
    };
    if let Some(allowed) = allocatable {
        if ids.iter().any(|id| !allowed.contains(id)) {
            return Err(refuse("unknown_strategy"));
        }
    }

    let mut weights: BTreeMap<String, Decimal> = match allocatable {
        Some(allowed) => allowed
            .iter()
            .map(|id| (id.clone(), Decimal::ZERO))
            .collect(),
        None => BTreeMap::new(),
    };
    let mut sum = Decimal::ZERO;
    for (id, value) in &entries {
        let w = fraction(value)?;
        sum += w;
        weights.insert(id.clone(), w);
    }
    let cash = fraction(&cash_value)?;
    sum += cash;
    if sum != Decimal::ONE {
        return Err(refuse("sum_not_one"));
    }
    Ok(Allocation { weights, cash })
}

/// A weight or cash value: a JSON string or number holding a decimal in [0, 1] that is a
/// multiple of 0.0001. The places are counted on the value read, so trailing zeros are not
/// counted, and the value is returned normalised (`0.60000` gives `0.6`, `-0.0` gives `0`).
fn fraction(value: &Value) -> Result<Decimal, ProposalError> {
    let text = match value {
        Value::String(s) => s.clone(),
        Value::Number(n) => n.to_string(),
        _ => return Err(refuse("not_json")),
    };
    let d = match Decimal::from_str(&text) {
        Ok(d) => d,
        Err(_) => Decimal::from_scientific(&text).map_err(|_| refuse("not_json"))?,
    };
    let d = d.normalize();
    if d < Decimal::ZERO || d > Decimal::ONE {
        return Err(refuse("out_of_range"));
    }
    if d.scale() > MAX_DECIMALS {
        return Err(refuse("too_many_decimals"));
    }
    Ok(d)
}

#[cfg(test)]
mod tests {
    use super::*;

    // The serde error text is discarded by `read`, so the `expecting` text of each visitor is
    // asserted here, on the private types.
    #[test]
    fn the_top_visitor_expects_a_json_object() {
        let err = serde_json::from_str::<Top>("1")
            .err()
            .map(|e| e.to_string());
        assert_eq!(
            err.as_deref(),
            Some("invalid type: integer `1`, expected a JSON object at line 1 column 1")
        );
    }

    #[test]
    fn the_entries_visitor_expects_a_json_object() {
        let err = serde_json::from_str::<Entries>("1")
            .err()
            .map(|e| e.to_string());
        assert_eq!(
            err.as_deref(),
            Some("invalid type: integer `1`, expected a JSON object at line 1 column 1")
        );
    }
}
