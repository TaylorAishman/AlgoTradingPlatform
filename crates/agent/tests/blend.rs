//! R-749: `Blend` signals the allocation-weighted sum of its parts (D-126).

use chrono::NaiveDate;
use pt_agent::blend::Blend;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::MemoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::strategy::Strategy;
use std::collections::BTreeMap;

const TOL: f64 = 1e-12; // f64 rounding of a product and a sum of two terms

struct Fixed {
    id: &'static str,
    signals: Vec<(&'static str, f64)>,
    ineligible: Vec<(&'static str, &'static str)>,
    error: Option<StrategyError>,
}

fn sym(s: &str) -> Symbol {
    Symbol::new(s).expect("a symbol")
}

fn date() -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date")
}

fn part(
    id: &'static str,
    signals: Vec<(&'static str, f64)>,
    ineligible: Vec<(&'static str, &'static str)>,
) -> Box<dyn Strategy> {
    Box::new(Fixed {
        id,
        signals,
        ineligible,
        error: None,
    })
}

impl Strategy for Fixed {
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
        _view: &dyn pt_core::view::HistoryView,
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

fn run(blend: &Blend) -> Result<SignalSet, StrategyError> {
    blend.signals(&[sym("SPY"), sym("TLT")], date(), &MemoryView::new())
}

#[test]
fn blend_signals_the_weighted_sum_of_its_parts() {
    let blend = Blend::new(
        "mix".to_string(),
        vec![
            (0.6, part("a", vec![("SPY", 1.0), ("TLT", -1.0)], vec![])),
            (0.4, part("b", vec![("SPY", 1.0)], vec![("TLT", "x")])),
        ],
    );
    let set = run(&blend).expect("signals");
    assert_eq!(set.asof, date());
    assert_eq!(set.signals.len(), 2);
    assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
    assert!((set.signals[&sym("TLT")] - -0.6).abs() < TOL);
    assert_eq!(set.ineligible, BTreeMap::new());
}

#[test]
fn blend_joins_reasons_of_a_symbol_ineligible_in_every_part_in_id_order() {
    let blend = Blend::new(
        "mix".to_string(),
        vec![
            (0.5, part("b", vec![("SPY", 1.0)], vec![("TLT", "rb")])),
            (0.5, part("a", vec![("SPY", 1.0)], vec![("TLT", "ra")])),
        ],
    );
    let set = run(&blend).expect("signals");
    assert_eq!(
        set.ineligible,
        BTreeMap::from([(sym("TLT"), "ra;rb".to_string())])
    );
    assert!(!set.signals.contains_key(&sym("TLT")));
    assert!((set.signals[&sym("SPY")] - 1.0).abs() < TOL);
}

#[test]
fn blend_of_no_parts_gives_no_signals() {
    let blend = Blend::new("empty".to_string(), vec![]);
    let set = run(&blend).expect("signals");
    assert_eq!(set.asof, date());
    assert!(set.signals.is_empty());
    assert!(set.ineligible.is_empty());
}

#[test]
fn blend_returns_the_error_of_a_failing_part() {
    let failing: Box<dyn Strategy> = Box::new(Fixed {
        id: "bad",
        signals: vec![],
        ineligible: vec![],
        error: Some(StrategyError::Invalid("boom".to_string())),
    });
    let blend = Blend::new(
        "mix".to_string(),
        vec![(0.5, part("a", vec![("SPY", 1.0)], vec![])), (0.5, failing)],
    );
    assert_eq!(run(&blend), Err(StrategyError::Invalid("boom".to_string())));
}

#[test]
fn blend_id_is_the_given_id() {
    let blend = Blend::new("my-blend".to_string(), vec![]);
    assert_eq!(blend.id(), "my-blend");
}

#[test]
fn blend_params_canonical_lists_id_weight_pairs_in_id_order() {
    let single = Blend::new("s".to_string(), vec![(0.6, part("a", vec![], vec![]))]);
    assert_eq!(single.params_canonical(), "a=0.6");

    let blend = Blend::new(
        "mix".to_string(),
        vec![
            (0.4, part("b", vec![], vec![])),
            (0.6, part("a", vec![], vec![])),
        ],
    );
    assert_eq!(blend.params_canonical(), "a=0.6;b=0.4");
}

#[test]
fn blend_multiplies_a_part_signal_by_its_weight() {
    let blend = Blend::new(
        "mix".to_string(),
        vec![(0.6, part("a", vec![("SPY", 0.5)], vec![]))],
    );
    let set = run(&blend).expect("signals");
    assert!((set.signals[&sym("SPY")] - 0.3).abs() < TOL);
}

#[test]
fn blend_debug_shows_its_id_and_id_weight_pairs() {
    let blend = Blend::new("mix".to_string(), vec![(0.6, part("a", vec![], vec![]))]);
    let text = format!("{blend:?}");
    assert!(text.contains("mix"), "{text}");
    assert!(text.contains("a=0.6"), "{text}");
}
