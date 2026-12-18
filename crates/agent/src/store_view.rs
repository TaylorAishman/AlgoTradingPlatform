//! Read-only loading of bundle inputs from the store.

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, TimeDelta, Utc};
use pt_calendar::cut::session_cut;
use pt_config::config::Config;
use pt_core::types::{Adjustment, Symbol};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{DocumentScope, RecordKind, RecordQuery, RecordRow, ScopedDocument};
use pt_text::normalize::clean;
use rust_decimal::prelude::ToPrimitive;

use crate::bundle::{
    BundleInputs, EventRow, FilingRow, FundamentalRow, HeadlineRow, MacroRow, PriceRow,
    StrategyRow, UniverseRow,
};
use crate::error::AgentError;
use crate::proposal::{from_json, Allocation};

/// The `universe` kind of a stock, whose rows get `fundamentals` (D-287).
const STOCK_KIND: &str = "stock";
/// The `universe` kind of a configured symbol that `[[stocks]]` does not name (D-269).
const ETF_KIND: &str = "etf";

/// Observations listed per entity under `macro` (Arch 6.9).
const MACRO_PER_ENTITY: usize = 3;

/// Days after the cut within which an `event` is listed by its `scheduled_at` (Arch 6.9).
const EVENT_DAYS: i64 = 14;
/// Days before the cut within which a `filing` record is listed by its `available_at`.
const FILING_DAYS: i64 = 30;

/// The first date read for `prices`: dates are stored as ISO text, so the bound keeps a
/// four-digit year (`NaiveDate::MIN` renders with a sign).
const FIRST_PRICE_DATE: Option<NaiveDate> = NaiveDate::from_ymd_opt(1, 1, 1);

/// Fills the identity, the universe, the strategies and `macro` of a bundle, reading records
/// strictly before `session_cut(session)` (R-759), and `prices` from bar versions fetched before
/// `created_at` plus one second (R-742, R-1099) with the previous allocation (R-742), and `events`, `filings` and `fundamentals` from rows available
/// before the cut and computed before `created_at` plus one second (R-736, R-1097), and
/// `headlines` from the non-duplicate documents of the counting session `session` computed
/// before `created_at` plus one second (R-827, R-1097).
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
    let known_at = known_by(created_at)?;

    let mut universe = universe_rows(store, cfg, session)?;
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

    let prices = universe
        .iter()
        .map(|row| price_rows(store, cfg, &row.symbol, session, known_at))
        .collect::<Result<Vec<Vec<PriceRow>>, AgentError>>()?
        .into_iter()
        .flatten()
        .collect();
    let previous_allocation = previous_allocation(store, cfg, agent_id, session, created_at)?;

    let horizon = cut_at
        .checked_add_signed(TimeDelta::days(EVENT_DAYS))
        .ok_or_else(|| AgentError::Invalid(format!("no event horizon after {cut_at}")))?;
    let events = records_of(store, RecordKind::Event, cut_at, None)?
        .iter()
        .map(|record| event_row(record, max_chars))
        .collect::<Result<Vec<Option<EventRow>>, AgentError>>()?
        .into_iter()
        .flatten()
        .filter(|row| row.scheduled_at > cut_at && row.scheduled_at <= horizon)
        .collect();

    let filings_from = cut_at
        .checked_sub_signed(TimeDelta::days(FILING_DAYS))
        .ok_or_else(|| AgentError::Invalid(format!("no filing window before {cut_at}")))?;
    let filings = records_of(store, RecordKind::Filing, cut_at, Some(filings_from))?
        .iter()
        .map(|record| {
            let known = store
                .features_known(&record.entity, "sim_cosine", Some(known_at))
                .map_err(|e| AgentError::Store(e.to_string()))?;
            let sim_cosine = known
                .iter()
                .rev()
                .find(|f| f.period == record.external_id && f.available_at < cut_at)
                .map(|f| f.value);
            let fields = fields_of(record)?;
            Ok(FilingRow {
                symbol: clean(record.entity.as_bytes(), max_chars).text,
                form: field_text(&fields, "form", max_chars),
                period_end: field_text(&fields, "period_end", max_chars),
                available_at: record.available_at,
                sim_cosine,
                backfilled: record.backfilled,
            })
        })
        .collect::<Result<Vec<FilingRow>, AgentError>>()?;

    let fundamentals = universe
        .iter()
        .filter(|row| row.kind == STOCK_KIND)
        .map(|stock| {
            let known = store
                .features_known(&stock.symbol, "gpa", Some(known_at))
                .map_err(|e| AgentError::Store(e.to_string()))?;
            let latest = known.into_iter().rev().find(|f| f.available_at < cut_at);
            Ok(latest.map(|f| FundamentalRow {
                symbol: stock.symbol.clone(),
                gpa: f.value,
                period_end: clean(f.period.as_bytes(), max_chars).text,
            }))
        })
        .filter_map(Result::transpose)
        .collect::<Result<Vec<FundamentalRow>, AgentError>>()?;

    let headlines = headline_rows(store, session, cut_at, max_chars, created_at)?;

    Ok(BundleInputs {
        agent_id: agent_id.to_string(),
        session,
        cut_at,
        created_at,
        universe,
        strategies,
        previous_allocation,
        prices,
        macro_rows,
        events,
        filings,
        fundamentals,
        headlines,
    })
}

/// The bound passed as `known_by` to `Store::documents_of` and `Store::features_known`:
/// `created_at + 1 s - 1 ns`, so a row is read when `computed_at < created_at + 1 s`, the bound
/// of D-285 (R-1097, R-1098, D-381, D-382), and as `as_of` to `Store::bars_asof` for `prices`
/// (R-1099, D-386). A `created_at + 1 s` that `chrono` cannot hold is `AgentError::Invalid`.
/// Public for the view of `trader agent propose` (R-1100).
pub fn known_by(created_at: DateTime<Utc>) -> Result<DateTime<Utc>, AgentError> {
    created_at
        .checked_add_signed(TimeDelta::seconds(1))
        .and_then(|bound| bound.checked_sub_signed(TimeDelta::nanoseconds(1)))
        .ok_or_else(|| AgentError::Invalid(format!("no bound one second after {created_at}")))
}

/// The `universe` of the bundle (R-828, D-287): the rows of the stored snapshot of `session`
/// when one is stored, each symbol checked by `Symbol::new`; else the `[[universe]]` symbols,
/// of kind `stock` when `[[stocks]]` names them and `etf` otherwise (D-269).
fn universe_rows(
    store: &Store,
    cfg: &Config,
    session: NaiveDate,
) -> Result<Vec<UniverseRow>, AgentError> {
    let snapshot = store
        .universe_on(session)
        .map_err(|e| AgentError::Store(e.to_string()))?;
    if !snapshot.is_empty() {
        return snapshot
            .into_iter()
            .map(|member| {
                Symbol::new(&member.symbol).map_err(|e| {
                    AgentError::Invalid(format!("universe snapshot {}: {e}", member.symbol))
                })?;
                Ok(UniverseRow {
                    symbol: member.symbol,
                    kind: member.kind,
                })
            })
            .collect();
    }
    let stocks: BTreeSet<&str> = cfg.stocks.iter().map(|s| s.symbol.as_str()).collect();
    let rows = cfg
        .universe
        .iter()
        .map(|i| {
            let kind = if stocks.contains(i.symbol.as_str()) {
                STOCK_KIND
            } else {
                ETF_KIND
            };
            UniverseRow {
                symbol: i.symbol.clone(),
                kind: kind.to_string(),
            }
        })
        .collect();
    Ok(rows)
}

/// `cut(t')` of the session `t'` before `session` in the stored calendar, `None` when the
/// calendar holds no session or none before `session` (Arch 6.8, window of a counting session).
fn window_start(store: &Store, session: NaiveDate) -> Result<Option<DateTime<Utc>>, AgentError> {
    let calendar = match store.calendar() {
        Ok(calendar) => calendar,
        Err(StoreError::NotFound(_)) => return Ok(None),
        Err(e) => return Err(AgentError::Store(e.to_string())),
    };
    let Some(before) = calendar.prev_session(session) else {
        return Ok(None);
    };
    let cut = session_cut(before)
        .ok_or_else(|| AgentError::Invalid(format!("no session cut on {before}")))?;
    Ok(Some(cut))
}

/// The `headlines` rows: per record the document of the greatest sanitiser version computed
/// before `created_at` plus one second in the window of the counting session, without
/// `duplicate_of` (Arch 6.8, D-237); `backfilled` from the record of the document (D-262);
/// `sestm` the `sestm_score` feature of the entity for period `session`, computed before
/// `created_at` plus one second and available before the cut (R-827, R-1097).
fn headline_rows(
    store: &Store,
    session: NaiveDate,
    cut_at: DateTime<Utc>,
    max_chars: usize,
    created_at: DateTime<Utc>,
) -> Result<Vec<HeadlineRow>, AgentError> {
    let available_from = window_start(store, session)?;
    let known_at = known_by(created_at)?;
    let mut documents = store
        .documents_of(&DocumentScope {
            kind: RecordKind::Headline,
            entity: None,
            available_from,
            cut: cut_at,
            known_by: Some(known_at),
        })
        .map_err(|e| AgentError::Store(e.to_string()))?;
    // Collected in version order, the map keeps the last, greatest, version of each record.
    documents.sort_by_key(|d| d.document.sanitizer_version);
    let latest: BTreeMap<i64, ScopedDocument> = documents
        .into_iter()
        .map(|d| (d.document.record_id, d))
        .collect();
    let backfilled: BTreeMap<i64, bool> =
        records_of(store, RecordKind::Headline, cut_at, available_from)?
            .iter()
            .map(|record| (record.id, record.backfilled))
            .collect();
    let period = session.to_string();
    latest
        .into_values()
        .filter(|d| d.document.duplicate_of.is_none())
        .map(|d| {
            let known = store
                .features_known(&d.entity, "sestm_score", Some(known_at))
                .map_err(|e| AgentError::Store(e.to_string()))?;
            let sestm = known
                .iter()
                .rev()
                .find(|f| f.period == period && f.available_at < cut_at)
                .map(|f| f.value);
            Ok(HeadlineRow {
                id: d.document.id,
                symbol: clean(d.entity.as_bytes(), max_chars).text,
                available_at: d.document.available_at,
                text: clean(d.document.text.as_bytes(), max_chars).text,
                stale: d.document.stale,
                sestm,
                backfilled: backfilled
                    .get(&d.document.record_id)
                    .copied()
                    .unwrap_or(false),
            })
        })
        .collect()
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

/// The records of `kind` available strictly before `cut_at` and at or after `from` when set.
fn records_of(
    store: &Store,
    kind: RecordKind,
    cut_at: DateTime<Utc>,
    from: Option<DateTime<Utc>>,
) -> Result<Vec<RecordRow>, AgentError> {
    store
        .records_before(&RecordQuery {
            kind,
            entity: None,
            cut: cut_at,
            available_from: from,
            limit: u32::MAX,
        })
        .map_err(|e| AgentError::Store(e.to_string()))
}

/// The stored fields of `record`, a JSON object of strings.
fn fields_of(record: &RecordRow) -> Result<BTreeMap<String, String>, AgentError> {
    serde_json::from_str(&record.fields_json)
        .map_err(|e| AgentError::Store(format!("fields of record {}: {e}", record.id)))
}

/// The field `name` of `fields`, cleaned, the empty text when absent (D-263).
fn field_text(fields: &BTreeMap<String, String>, name: &str, max_chars: usize) -> String {
    let raw = fields.get(name).map_or("", String::as_str);
    clean(raw.as_bytes(), max_chars).text
}

/// One `events` row from an `event` record, `None` without a field `scheduled_at` read as
/// RFC 3339 text (R-736, D-263).
fn event_row(record: &RecordRow, max_chars: usize) -> Result<Option<EventRow>, AgentError> {
    let fields = fields_of(record)?;
    let Some(scheduled) = fields.get("scheduled_at") else {
        return Ok(None);
    };
    let Ok(scheduled_at) = DateTime::parse_from_rfc3339(scheduled) else {
        return Ok(None);
    };
    Ok(Some(EventRow {
        name: field_text(&fields, "name", max_chars),
        scheduled_at: scheduled_at.with_timezone(&Utc),
        backfilled: record.backfilled,
    }))
}

/// The last `agent.price_sessions` adjusted bars of `symbol` through `session`, each version
/// fetched at or before `known_at`, the `known_by` of `created_at` (R-742, R-1099, D-263, D-386).
fn price_rows(
    store: &Store,
    cfg: &Config,
    symbol: &str,
    session: NaiveDate,
    known_at: DateTime<Utc>,
) -> Result<Vec<PriceRow>, AgentError> {
    let parsed = Symbol::new(symbol).map_err(|e| AgentError::Invalid(format!("{symbol}: {e}")))?;
    let first =
        FIRST_PRICE_DATE.ok_or_else(|| AgentError::Invalid("no first price date".to_string()))?;
    let count = usize::try_from(cfg.agent.price_sessions)
        .map_err(|e| AgentError::Invalid(format!("agent.price_sessions: {e}")))?;
    let bars = store
        .bars_asof(
            &parsed,
            Adjustment::All,
            &cfg.data.feed,
            first,
            session,
            Some(known_at),
        )
        .map_err(|e| AgentError::Store(e.to_string()))?;
    let skipped = bars.len().saturating_sub(count);
    bars.iter()
        .skip(skipped)
        .map(|bar| {
            let close = bar.close.value().to_f64().ok_or_else(|| {
                AgentError::Invalid(format!("close of {symbol} on {} has no f64", bar.date))
            })?;
            Ok(PriceRow {
                symbol: symbol.to_string(),
                date: bar.date,
                close,
            })
        })
        .collect()
}

/// `from_json` of the allocation of the `valid` proposal of the primary seed (the first of
/// `model.seeds`, D-169) with the latest session before `session`, among the rows stored before
/// `created_at` plus one second (R-973, D-285); `None` without such a row.
fn previous_allocation(
    store: &Store,
    cfg: &Config,
    agent_id: &str,
    session: NaiveDate,
    created_at: DateTime<Utc>,
) -> Result<Option<Allocation>, AgentError> {
    let Some(&primary) = cfg.model.seeds.first() else {
        return Ok(None);
    };
    let seed = i64::try_from(primary)
        .map_err(|e| AgentError::Invalid(format!("model.seeds {primary}: {e}")))?;
    let bound = created_at
        .checked_add_signed(TimeDelta::seconds(1))
        .ok_or_else(|| AgentError::Invalid(format!("no bound one second after {created_at}")))?;
    let rows = store
        .proposals(agent_id)
        .map_err(|e| AgentError::Store(e.to_string()))?;
    // `proposals` is ordered by session: read from the end, the first match is the latest.
    let row = rows.into_iter().rev().find(|r| {
        r.seed == seed && r.status == "valid" && r.session < session && r.created_at < bound
    });
    match row.and_then(|r| r.allocation_json) {
        Some(json) => from_json(&json).map(Some),
        None => Ok(None),
    }
}
