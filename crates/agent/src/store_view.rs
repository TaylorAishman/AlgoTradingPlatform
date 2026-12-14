//! Read-only loading of bundle inputs from the store.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_calendar::cut::session_cut;
use pt_config::config::Config;
use pt_store::db::Store;
use pt_store::pit::{RecordKind, RecordQuery, RecordRow};
use pt_text::normalize::clean;

use crate::bundle::{BundleInputs, MacroRow, StrategyRow, UniverseRow};
use crate::error::AgentError;

/// Observations listed per entity under `macro` (Arch 6.9).
const MACRO_PER_ENTITY: usize = 3;

/// Fills the identity, the universe, the strategies and `macro` of a bundle, reading records
/// strictly before `session_cut(session)` (R-759). The other sections are empty.
pub fn load_inputs(
    store: &Store,
    cfg: &Config,
    agent_id: &str,
    allocatable: &BTreeSet<String>,
    session: NaiveDate,
    created_at: DateTime<Utc>,
) -> Result<BundleInputs, AgentError> {
    let cut_at = session_cut(session)
        .ok_or_else(|| AgentError::Invalid(format!("no session cut on {session}")))?;
    let max_chars = cfg.agent.max_text_chars as usize;

    let mut universe: Vec<UniverseRow> = cfg
        .universe
        .iter()
        .map(|i| UniverseRow {
            symbol: i.symbol.clone(),
            kind: "etf".to_string(),
        })
        .collect();
    universe.sort_by(|a, b| a.symbol.cmp(&b.symbol));

    let mut strategies: Vec<StrategyRow> = cfg
        .agent
        .tools
        .iter()
        .map(|id| StrategyRow {
            id: id.clone(),
            allocatable: allocatable.contains(id),
        })
        .collect();
    strategies.sort_by(|a, b| a.id.cmp(&b.id));

    let observations = store
        .records_before(&RecordQuery {
            kind: RecordKind::Observation,
            entity: None,
            cut: cut_at,
            available_from: None,
            limit: u32::MAX,
        })
        .map_err(|e| AgentError::Store(e.to_string()))?;
    // Order by `available_at`, then `published_at` with none first, then `id` (R-959, Q-R22):
    // read from the end, the first `MACRO_PER_ENTITY` rows of an entity are its latest. The
    // count is kept per stored entity, not per cleaned `series` (D-269).
    let mut ordered: Vec<&RecordRow> = observations.iter().collect();
    ordered.sort_by_key(|record| (record.available_at, record.published_at, record.id));
    let mut listed: BTreeMap<&str, usize> = BTreeMap::new();
    let macro_rows = ordered
        .into_iter()
        .rev()
        .filter(|record| {
            let count = listed.entry(record.entity.as_str()).or_insert(0);
            *count += 1;
            *count <= MACRO_PER_ENTITY
        })
        .map(|record| macro_row(record, max_chars))
        .collect::<Result<Vec<MacroRow>, AgentError>>()?;

    Ok(BundleInputs {
        agent_id: agent_id.to_string(),
        session,
        cut_at,
        created_at,
        universe,
        strategies,
        previous_allocation: None,
        prices: vec![],
        macro_rows,
        events: vec![],
        filings: vec![],
        fundamentals: vec![],
        headlines: vec![],
    })
}

/// One `macro` row from an `observation` record: its entity as `series` and its fields `date`
/// and `value`, cleaned, the empty text when absent (D-263, D-269).
fn macro_row(record: &RecordRow, max_chars: usize) -> Result<MacroRow, AgentError> {
    let fields: BTreeMap<String, String> = serde_json::from_str(&record.fields_json)
        .map_err(|e| AgentError::Store(format!("fields of record {}: {e}", record.id)))?;
    let field = |name: &str| {
        let raw = fields.get(name).map_or("", String::as_str);
        clean(raw.as_bytes(), max_chars).text
    };
    Ok(MacroRow {
        series: clean(record.entity.as_bytes(), max_chars).text,
        date: field("date"),
        value: field("value"),
        available_at: record.available_at,
        backfilled: record.backfilled,
    })
}
