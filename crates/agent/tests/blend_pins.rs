//! R-1007: `Blend` orders its parts by ID, writes `params_canonical`, adds parts
//! of one ID, joins reasons and returns the first error in part order (D-320, D-126).

use chrono::NaiveDate;
use pt_agent::blend::Blend;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::{HistoryView, MemoryView};
use pt_strategy::error::StrategyError;
use pt_strategy::strategy::Strategy;
use std::collections::BTreeMap;

const TOL: f64 = 1e-12; // R-1007: a signal is compared within 1e-12

/// A test part: returns the stated signals and reasons, or the stated error.
struct Part {
    id: &'static str,
    signals: Vec<(&'static str, f64)>,
    ineligible: Vec<(&'static str, &'static str)>,
    error: Option<StrategyError>,
}

impl Strategy for Part {
    fn id(&self) -> &str {
        self.id
    }
    fn params_canonical(&self) -> String {
        String::new()
    }
    fn signals(
        &self,
        _universe: &[Symbol],
        asof: NaiveDate,
        _view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        if let Some(e) = &self.error {
            return Err(e.clone());
        }
        Ok(SignalSet {
            asof,
            signals: self.signals.iter().map(|(s, v)| (sym(s), *v)).collect(),
            ineligible: self
                .ineligible
                .iter()
                .map(|(s, r)| (sym(s), r.to_string()))
                .collect(),
        })
    }
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("a symbol")
}

fn asof() -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 2, 29).expect("a date")
}

fn part(
    weight: f64,
    id: &'static str,
    signals: Vec<(&'static str, f64)>,
    ineligible: Vec<(&'static str, &'static str)>,
) -> (f64, Box<dyn Strategy>) {
    (
        weight,
        Box::new(Part {
            id,
            signals,
            ineligible,
            error: None,
        }),
    )
}

fn failing(weight: f64, id: &'static str, message: &str) -> (f64, Box<dyn Strategy>) {
    (
        weight,
        Box::new(Part {
            id,
            signals: vec![],
            ineligible: vec![],
            error: Some(StrategyError::Invalid(message.to_string())),
        }),
    )
}

fn run(blend: &Blend) -> Result<SignalSet, StrategyError> {
    blend.signals(&[sym("SPY"), sym("TLT")], asof(), &MemoryView::new())
}

fn blend(parts: Vec<(f64, Box<dyn Strategy>)>) -> Blend {
    Blend::new("mix".to_string(), parts)
}

// R-1007 (1)
#[test]
fn params_canonical_lists_parts_in_id_order_not_given_order() {
    let b = blend(vec![
        part(0.4, "b", vec![], vec![]),
        part(0.6, "a", vec![], vec![]),
    ]);
    assert_eq!(b.params_canonical(), "a=0.6;b=0.4");
}

// R-1007 (1)
#[test]
fn params_canonical_writes_weights_with_display_of_f64() {
    let b = blend(vec![
        part(1.0, "a", vec![], vec![]),
        part(0.25, "b", vec![], vec![]),
        part(0.1 + 0.2, "c", vec![], vec![]),
    ]);
    assert_eq!(b.params_canonical(), "a=1;b=0.25;c=0.30000000000000004");
}

// R-1007 (1)
#[test]
fn params_canonical_of_no_part_is_the_empty_text() {
    assert_eq!(blend(vec![]).params_canonical(), "");
}

// R-1007 (2)
#[test]
fn parts_of_one_id_keep_given_order_and_their_signals_add() {
    let b = blend(vec![
        part(0.5, "a", vec![("SPY", 1.0)], vec![]),
        part(0.25, "a", vec![("SPY", 1.0)], vec![]),
    ]);
    assert_eq!(b.params_canonical(), "a=0.5;a=0.25");
    let set = run(&b).expect("signals");
    assert_eq!(set.signals.len(), 1);
    assert!((set.signals[&sym("SPY")] - 0.75).abs() < TOL);
}

// R-1007 (2), the other given order: a sort that is not stable would show here or above
#[test]
fn parts_of_one_id_given_in_reverse_weight_order_keep_that_order() {
    let b = blend(vec![
        part(0.25, "a", vec![("SPY", 1.0)], vec![]),
        part(0.5, "a", vec![("SPY", 1.0)], vec![]),
    ]);
    assert_eq!(b.params_canonical(), "a=0.25;a=0.5");
}

// R-1007 (3)
#[test]
fn reasons_join_in_id_order_and_a_symbol_with_a_signal_has_no_reason() {
    let b = blend(vec![
        part(0.5, "b", vec![("SPY", 1.0)], vec![("TLT", "y")]),
        part(0.5, "a", vec![("SPY", 1.0)], vec![("TLT", "x")]),
    ]);
    let set = run(&b).expect("signals");
    assert_eq!(
        set.ineligible,
        BTreeMap::from([(sym("TLT"), "x;y".to_string())])
    );
    assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
    assert!(!set.ineligible.contains_key(&sym("SPY")));
}

// R-1007 (3)
#[test]
fn reasons_of_parts_of_one_id_join_in_given_order() {
    let b = blend(vec![
        part(0.5, "a", vec![], vec![("TLT", "r1")]),
        part(0.5, "a", vec![], vec![("TLT", "r2")]),
    ]);
    let set = run(&b).expect("signals");
    assert_eq!(
        set.ineligible,
        BTreeMap::from([(sym("TLT"), "r1;r2".to_string())])
    );
    assert!(set.signals.is_empty());
}

// R-1007 (4)
#[test]
fn a_symbol_signalled_by_one_part_has_its_signal_and_no_reason() {
    let b = blend(vec![
        part(0.6, "a", vec![("SPY", 1.0), ("TLT", -1.0)], vec![]),
        part(0.4, "b", vec![("SPY", 1.0)], vec![("TLT", "x")]),
    ]);
    let set = run(&b).expect("signals");
    assert!((set.signals[&sym("TLT")] - -0.6).abs() < TOL);
    assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
    assert_eq!(set.ineligible, BTreeMap::new());
}

// R-1007 (5)
#[test]
fn the_error_of_the_first_failing_part_in_id_order_is_returned() {
    let b = blend(vec![
        failing(0.5, "b", "b fails"),
        failing(0.5, "a", "a fails"),
    ]);
    assert_eq!(run(&b), Err(StrategyError::Invalid("a fails".to_string())));
}

// R-1007 (5)
#[test]
fn the_error_of_a_failing_part_is_returned_when_an_earlier_part_succeeds() {
    let b = blend(vec![
        part(0.5, "a", vec![("SPY", 1.0)], vec![]),
        failing(0.5, "b", "b fails"),
    ]);
    assert_eq!(run(&b), Err(StrategyError::Invalid("b fails".to_string())));
}

// R-1007 (6)
#[test]
fn the_set_has_the_given_asof_and_omits_a_symbol_no_part_names() {
    let b = blend(vec![part(1.0, "a", vec![("SPY", 1.0)], vec![])]);
    let set = run(&b).expect("signals");
    assert_eq!(set.asof, asof());
    assert!(!set.signals.contains_key(&sym("TLT")));
    assert!(!set.ineligible.contains_key(&sym("TLT")));
}
