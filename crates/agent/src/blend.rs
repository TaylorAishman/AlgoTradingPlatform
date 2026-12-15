//! A strategy that blends weighted strategies.

use chrono::NaiveDate;
use pt_core::signal::SignalSet;
use pt_core::types::Symbol;
use pt_core::view::HistoryView;
use pt_strategy::error::StrategyError;
use pt_strategy::strategy::Strategy;
use std::collections::BTreeMap;
use std::fmt;

/// Signals the weighted sum of the signals of its parts (D-126).
pub struct Blend {
    id: String,
    /// Weight and strategy of each part, in part-id order.
    parts: Vec<(f64, Box<dyn Strategy>)>,
}

impl Blend {
    /// A blend named `id` of the weighted `parts`.
    pub fn new(id: String, mut parts: Vec<(f64, Box<dyn Strategy>)>) -> Blend {
        parts.sort_by(|a, b| a.1.id().cmp(b.1.id()));
        Blend { id, parts }
    }
}

/// Prints the ID and the weight of each part; a `dyn Strategy` is not `Debug`.
impl fmt::Debug for Blend {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Blend")
            .field("id", &self.id)
            .field("parts", &self.params_canonical())
            .finish()
    }
}

impl Strategy for Blend {
    fn id(&self) -> &str {
        &self.id
    }

    /// The `id=weight` pairs of the parts joined by `;`, in part-id order.
    fn params_canonical(&self) -> String {
        let pairs: Vec<String> = self
            .parts
            .iter()
            .map(|(weight, part)| format!("{}={}", part.id(), weight))
            .collect();
        pairs.join(";")
    }

    /// `signal_s = sum_k w_k * signal_k,s` over the parts that signal `s`.
    /// A symbol no part signals is ineligible with the parts' reasons joined
    /// by `;` in part-id order. The first error of a part is returned.
    fn signals(
        &self,
        universe: &[Symbol],
        asof: NaiveDate,
        view: &dyn HistoryView,
    ) -> Result<SignalSet, StrategyError> {
        let sets = self
            .parts
            .iter()
            .map(|(weight, part)| part.signals(universe, asof, view).map(|set| (*weight, set)))
            .collect::<Result<Vec<(f64, SignalSet)>, StrategyError>>()?;

        let signals = sets
            .iter()
            .flat_map(|(weight, set)| {
                set.signals
                    .iter()
                    .map(move |(symbol, value)| (symbol, weight * value))
            })
            .fold(BTreeMap::new(), |mut sums, (symbol, term)| {
                *sums.entry(symbol.clone()).or_insert(0.0) += term;
                sums
            });

        let reasons = sets
            .iter()
            .flat_map(|(_, set)| set.ineligible.iter())
            .filter(|(symbol, _)| !signals.contains_key(*symbol))
            .fold(
                BTreeMap::<Symbol, Vec<&str>>::new(),
                |mut lists, (symbol, reason)| {
                    lists.entry(symbol.clone()).or_default().push(reason);
                    lists
                },
            );
        let ineligible = reasons
            .into_iter()
            .map(|(symbol, list)| (symbol, list.join(";")))
            .collect();

        Ok(SignalSet {
            asof,
            signals,
            ineligible,
        })
    }
}
