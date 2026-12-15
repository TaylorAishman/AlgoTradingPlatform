//! Derives stored documents from stored records (architecture 6.4, 6.8).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, NaiveDate, Utc};
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::cut::counting_session;
use pt_config::config::Config;
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{
    DocumentScope, NewDocument, NewFeature, RecordKind, RecordQuery, RecordRow, ScopedDocument,
    TextModelRow,
};
use pt_text::markup::strip_markup;
use pt_text::normalize::{clean, Cleaned, SANITIZER_VERSION};
use pt_text::novelty::novelty;
use pt_text::sestm::{sestm_score, SestmModel};
use pt_text::tf::{cosine, term_counts, TermCounts};
use pt_text::tokens::{content_words, words};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde_json::Value;
use sha2::{Digest, Sha256};

use crate::error::DataError;

/// The cap of a headline document is `agent.max_text_chars` times this factor.
const HEADLINE_CAP_FACTOR: usize = 10;

/// A headline whose novelty against its prior is below this is stale (Arch 6.8).
const STALE_NOVELTY: f64 = 0.75;

/// The number of sessions before a headline's counting session whose
/// headlines form its prior (S167-F13).
const PRIOR_SESSIONS: usize = 5;

/// The name and version of the feature `gpa` (Arch 6.4, 6.8 "Feature gpa").
const GPA_NAME: &str = "gpa";
const GPA_VERSION: u32 = 1;

/// The three fundamental concepts that `gpa` reads (S163-F11).
const REVENUE: &str = "revenue";
const COST_OF_REVENUE: &str = "cost_of_revenue";
const ASSETS: &str = "assets";

/// The name and version of the feature `sim_cosine` (Arch 6.4, 6.8 "Feature
/// sim_cosine").
const SIM_COSINE_NAME: &str = "sim_cosine";
const SIM_COSINE_VERSION: u32 = 1;

/// The forms whose documents get `sim_cosine` (Arch 6.8).
const SIM_COSINE_FORMS: [&str; 2] = ["10-K", "10-Q"];

/// The prior-year report's `period_end` lies this many days earlier,
/// both ends included (S165-X03; Arch 6.8).
const PRIOR_YEAR_MIN_DAYS: i64 = 350;
const PRIOR_YEAR_MAX_DAYS: i64 = 380;

/// The name and version of the feature `sestm_score` (Arch 6.4, 6.8 "Feature
/// sestm_score").
const SESTM_SCORE_NAME: &str = "sestm_score";
const SESTM_SCORE_VERSION: u32 = 1;

/// The name of the stored SESTM text model (R-730, R-731).
pub(crate) const SESTM_MODEL_NAME: &str = "sestm";

/// The record field that tags a headline with its symbols, separated by `,`
/// (R-730).
const SYMBOLS_FIELD: &str = "symbols";

/// The latest value of each concept of one period, with its `available_at`.
type PeriodInputs = BTreeMap<String, (Decimal, DateTime<Utc>)>;

/// The `form` and `period_end` of the filing records of one stock, by
/// `external_id`.
type FilingForms = BTreeMap<String, (String, NaiveDate)>;

/// How one fundamental record enters the feature `gpa`.
enum AnnualInput {
    /// An annual record of one of the three concepts with a decimal value.
    Used {
        period_end: String,
        concept: String,
        value: Decimal,
    },
    /// Not an annual record of one of the three concepts.
    Unused,
    /// An annual record of one of the three concepts without a decimal
    /// value or a `period_end`.
    Invalid,
}

/// The counts of one `derive` run.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeriveReport {
    pub documents: usize,
    pub duplicates: usize,
    pub features: usize,
    pub skipped: usize,
}

/// Stores one cleaned document of the current sanitiser version for each
/// headline or document record that has none. A headline record without a
/// field `text`, and a document record whose payload is not stored, count in
/// `skipped`. A headline document is marked as the duplicate of an earlier
/// headline document of the same entity and text, and as stale when its
/// novelty against the prior of five sessions is below 0.75. A headline with
/// no counting session gets no stale mark. Then the features `gpa`,
/// `sim_cosine` and `sestm_score` are stored.
pub fn derive(store: &Store, cfg: &Config, now: DateTime<Utc>) -> Result<DeriveReport, DataError> {
    let headline_cap = headline_cap(cfg)?;
    let doc_cap = doc_cap(cfg)?;
    let calendar = stored_calendar(store)?;
    let mut report = DeriveReport {
        documents: 0,
        duplicates: 0,
        features: 0,
        skipped: 0,
    };
    for record in store.records_without_document(SANITIZER_VERSION)? {
        if record.kind == RecordKind::Headline {
            match headline_text(&record) {
                Some(raw) => {
                    let cleaned = clean(raw.as_bytes(), headline_cap);
                    let text_sha256 = hex_sha256(cleaned.text.as_bytes());
                    let earlier = earlier_headlines(store, &record)?;
                    let duplicate_of = duplicate_of(&earlier, &text_sha256);
                    let stale = is_stale(calendar.as_ref(), &record, &cleaned.text, &earlier);
                    let added = put_row(
                        store,
                        &record,
                        &cleaned,
                        &text_sha256,
                        duplicate_of,
                        stale,
                        now,
                    )?;
                    if added {
                        report.documents += 1;
                        if duplicate_of.is_some() {
                            report.duplicates += 1;
                        }
                    }
                }
                None => report.skipped += 1,
            }
        }
        if record.kind == RecordKind::Document {
            match store.payload(&record.payload_sha256)? {
                Some(body) => {
                    let text = strip_markup(&String::from_utf8_lossy(&body));
                    let cleaned = clean(text.as_bytes(), doc_cap);
                    let text_sha256 = hex_sha256(cleaned.text.as_bytes());
                    if put_row(store, &record, &cleaned, &text_sha256, None, None, now)? {
                        report.documents += 1;
                    }
                }
                None => report.skipped += 1,
            }
        }
    }
    derive_gpa(store, cfg, now, &mut report)?;
    derive_sim_cosine(store, cfg, now, &mut report)?;
    if let Some(calendar) = &calendar {
        derive_sestm_score(store, cfg, calendar, now, &mut report)?;
    }
    Ok(report)
}

/// Stores the feature `gpa` of each `[[stocks]]` symbol and `period_end`
/// from the annual fundamentals available before `now` (Arch 6.8 "Feature
/// gpa"). A record's entity is mapped to its stock by `stock_symbol` (R-734).
/// Each concept is the record of the greatest `available_at`; the value is
/// `(revenue - cost_of_revenue) / assets`; `assets <= 0` or a missing concept
/// gives no row. Stored rows count in `features`; a record whose entity maps
/// to no stock, and an annual record of a concept without a decimal value,
/// count in `skipped`.
fn derive_gpa(
    store: &Store,
    cfg: &Config,
    now: DateTime<Utc>,
    report: &mut DeriveReport,
) -> Result<(), DataError> {
    let query = RecordQuery {
        kind: RecordKind::Fundamental,
        entity: None,
        cut: now,
        available_from: None,
        limit: u32::MAX,
    };
    let mut stocks: BTreeMap<&str, BTreeMap<String, PeriodInputs>> = BTreeMap::new();
    for record in store.records_before(&query)? {
        let Some(symbol) = stock_symbol(cfg, &record.entity) else {
            report.skipped += 1;
            continue;
        };
        match annual_input(&record) {
            AnnualInput::Used {
                period_end,
                concept,
                value,
            } => {
                let periods = stocks.entry(symbol).or_default();
                let inputs = periods.entry(period_end).or_default();
                inputs.insert(concept, (value, record.available_at));
            }
            AnnualInput::Unused => {}
            AnnualInput::Invalid => report.skipped += 1,
        }
    }
    for (symbol, periods) in &stocks {
        let computed: Vec<_> = periods
            .iter()
            .filter_map(|(period_end, inputs)| {
                let (value, available_at, inputs_sha256) = gpa_of(inputs)?;
                Some((period_end, value, available_at, inputs_sha256))
            })
            .collect();
        let rows: Vec<NewFeature> = computed
            .iter()
            .map(
                |(period_end, value, available_at, inputs_sha256)| NewFeature {
                    entity: symbol,
                    name: GPA_NAME,
                    version: GPA_VERSION,
                    period: period_end,
                    value: *value,
                    available_at: *available_at,
                    computed_at: now,
                    inputs_sha256,
                },
            )
            .collect();
        let stats = store.put_features(&rows)?;
        report.features += stats.inserted;
    }
    Ok(())
}

/// Stores the feature `sim_cosine` of each filing document of a
/// `[[stocks]]` symbol available before `now` whose filing has the form
/// `10-K` or `10-Q` (Arch 6.8 "Feature sim_cosine" and "Document readers,
/// exact"). The entity of a filing or document record is mapped to its stock
/// by `stock_symbol` (R-734); a record that maps to no stock is not read. The
/// value is the cosine of the term counts of its text and of the text of the
/// last earlier document of the same stock and form whose `period_end` lies
/// 350 to 380 days earlier; no such document gives no row. Stored rows count
/// in `features`.
fn derive_sim_cosine(
    store: &Store,
    cfg: &Config,
    now: DateTime<Utc>,
    report: &mut DeriveReport,
) -> Result<(), DataError> {
    let forms = filing_forms(store, cfg, now)?;
    let scope = DocumentScope {
        kind: RecordKind::Document,
        entity: None,
        available_from: None,
        cut: now,
        known_by: None,
    };
    let stocks: BTreeMap<&str, Vec<ScopedDocument>> = latest_versions(store.documents_of(&scope)?)
        .into_iter()
        .filter_map(|row| Some((stock_symbol(cfg, &row.entity)?, row)))
        .fold(BTreeMap::new(), |mut stocks, (symbol, row)| {
            stocks.entry(symbol).or_default().push(row);
            stocks
        });
    let no_filings = BTreeMap::new();
    for (symbol, documents) in &stocks {
        let filings = forms.get(symbol).unwrap_or(&no_filings);
        let computed: Vec<_> = documents
            .iter()
            .filter_map(|current| {
                let (form, period_end) = filings.get(&current.external_id)?;
                if !SIM_COSINE_FORMS.contains(&form.as_str()) {
                    return None;
                }
                let prior = prior_year_document(documents, current, form, *period_end, filings)?;
                let d1 = term_counts(&words(&current.document.text));
                let d2 = term_counts(&words(&prior.document.text));
                let value = cosine(&d1, &d2)?;
                let text = format!(
                    "{}\n{}",
                    current.document.text_sha256, prior.document.text_sha256
                );
                Some((current, value, hex_sha256(text.as_bytes())))
            })
            .collect();
        let rows: Vec<NewFeature> = computed
            .iter()
            .map(|(current, value, inputs_sha256)| NewFeature {
                entity: symbol,
                name: SIM_COSINE_NAME,
                version: SIM_COSINE_VERSION,
                period: &current.external_id,
                value: *value,
                available_at: current.document.available_at,
                computed_at: now,
                inputs_sha256,
            })
            .collect();
        let stats = store.put_features(&rows)?;
        report.features += stats.inserted;
    }
    Ok(())
}

/// Stores the feature `sestm_score` of each `[[stocks]]` symbol and counting
/// session (Arch 6.8 "Feature sestm_score" and "Document readers, exact";
/// R-730). One read takes the headline documents available before `now`;
/// grouping them by counting session gives, for each session `t`, the window
/// of `t` cut at `now`. A document with `duplicate_of` set, without a
/// counting session, or not tagged with exactly one configured stock is not
/// used. The model of session `t` is `text_model_before("sestm", t)`; a
/// session without one gets no row. The value is the mean `sestm_score` of
/// the documents that have one, with `tools.sestm_lambda`; none gives no
/// row. `available_at` is the latest of the documents and the model's
/// `created_at`; `period` is `t`. Stored rows count in `features`.
fn derive_sestm_score(
    store: &Store,
    cfg: &Config,
    calendar: &TradingCalendar,
    now: DateTime<Utc>,
    report: &mut DeriveReport,
) -> Result<(), DataError> {
    let lambda = cfg
        .tools
        .sestm_lambda
        .to_f64()
        .ok_or_else(|| DataError::Invalid("tools.sestm_lambda does not fit f64".to_string()))?;
    let scope = DocumentScope {
        kind: RecordKind::Headline,
        entity: None,
        available_from: None,
        cut: now,
        known_by: None,
    };
    let sessions: BTreeMap<NaiveDate, BTreeMap<&str, Vec<ScopedDocument>>> =
        latest_versions(store.documents_of(&scope)?)
            .into_iter()
            .filter(|row| row.document.duplicate_of.is_none())
            .filter_map(|row| {
                let session = counting_session(calendar, row.document.available_at)?;
                let symbol = tagged_stock(cfg, &row.fields_json)?;
                Some((session, symbol, row))
            })
            .fold(BTreeMap::new(), |mut sessions, (session, symbol, row)| {
                let stocks: &mut BTreeMap<&str, Vec<ScopedDocument>> =
                    sessions.entry(session).or_default();
                stocks.entry(symbol).or_default().push(row);
                sessions
            });
    for (session, stocks) in &sessions {
        let Some(model_row) = store.text_model_before(SESTM_MODEL_NAME, *session, None)? else {
            continue;
        };
        let model = sestm_model(&model_row)?;
        let period = session.format("%Y-%m-%d").to_string();
        let computed: Vec<_> = stocks
            .iter()
            .filter_map(|(symbol, documents)| {
                let (value, available_at, inputs_sha256) =
                    sestm_mean(&model, &model_row, documents, lambda)?;
                Some((*symbol, value, available_at, inputs_sha256))
            })
            .collect();
        let rows: Vec<NewFeature> = computed
            .iter()
            .map(|(symbol, value, available_at, inputs_sha256)| NewFeature {
                entity: symbol,
                name: SESTM_SCORE_NAME,
                version: SESTM_SCORE_VERSION,
                period: &period,
                value: *value,
                available_at: *available_at,
                computed_at: now,
                inputs_sha256,
            })
            .collect();
        let stats = store.put_features(&rows)?;
        report.features += stats.inserted;
    }
    Ok(())
}

/// The value, `available_at` and `inputs_sha256` of `sestm_score` for the
/// headline documents of one stock and session; `None` when no document has
/// a score. The value is the mean score of the documents that have one, on
/// the term counts of their content words. `available_at` is the latest of
/// every document and of the model's `created_at`. `inputs_sha256` is the
/// lower-case hex SHA-256 of the line `model=<id>` followed by one line per
/// document, its `text_sha256`, in read order, joined by a line feed.
fn sestm_mean(
    model: &SestmModel,
    model_row: &TextModelRow,
    documents: &[ScopedDocument],
    lambda: f64,
) -> Option<(f64, DateTime<Utc>, String)> {
    let scores: Vec<f64> = documents
        .iter()
        .filter_map(|row| {
            let doc = term_counts(&content_words(&row.document.text));
            sestm_score(model, &doc, lambda)
        })
        .collect();
    if scores.is_empty() {
        return None;
    }
    let value = scores.iter().sum::<f64>() / scores.len() as f64;
    let available_at = documents
        .iter()
        .map(|row| row.document.available_at)
        .fold(model_row.created_at, DateTime::max);
    let text = documents
        .iter()
        .fold(format!("model={}", model_row.id), |mut text, row| {
            text.push('\n');
            text.push_str(&row.document.text_sha256);
            text
        });
    Some((value, available_at, hex_sha256(text.as_bytes())))
}

/// The one `[[stocks]]` symbol that a headline is tagged with: the field
/// `symbols` of its record, split at `,`, each tag trimmed and mapped by
/// `stock_symbol`. `None` when the field is absent, the stored fields are not
/// a JSON object of strings, or the tags map to no stock or to more than one.
pub(crate) fn tagged_stock<'a>(cfg: &'a Config, fields_json: &str) -> Option<&'a str> {
    let parsed: Result<BTreeMap<String, String>, _> = serde_json::from_str(fields_json);
    let symbols = parsed.ok()?.remove(SYMBOLS_FIELD)?;
    let stocks: BTreeSet<&str> = symbols
        .split(',')
        .filter_map(|tag| stock_symbol(cfg, tag.trim()))
        .collect();
    if stocks.len() != 1 {
        return None;
    }
    stocks.into_iter().next()
}

/// Reads the `body_json` of a stored `sestm` text model. The body is the JSON
/// object `{"words":[<text>, ...],"o_plus":[<number>, ...],"o_minus":[<number>, ...]}`:
/// the three fields of `pt_text::sestm::SestmModel`, under their field names,
/// with one entry per word in each list and the entries of `o_plus` and
/// `o_minus` in the order of `words`. `fit_sestm_if_due` (R-731) writes this
/// shape. Any other body is an error.
fn sestm_model(row: &TextModelRow) -> Result<SestmModel, DataError> {
    let invalid = || DataError::Invalid(format!("text model {} is not a sestm model", row.id));
    let body: Value = serde_json::from_str(&row.body_json).map_err(|_| invalid())?;
    let words: Option<Vec<String>> = body
        .get("words")
        .and_then(Value::as_array)
        .and_then(|list| {
            list.iter()
                .map(|word| word.as_str().map(str::to_string))
                .collect()
        });
    let o_plus = number_list(&body, "o_plus");
    let o_minus = number_list(&body, "o_minus");
    let (Some(words), Some(o_plus), Some(o_minus)) = (words, o_plus, o_minus) else {
        return Err(invalid());
    };
    if o_plus.len() != words.len() || o_minus.len() != words.len() {
        return Err(invalid());
    }
    Ok(SestmModel {
        words,
        o_plus,
        o_minus,
    })
}

/// The list of numbers under `key` of a JSON object; `None` when it is
/// absent or holds anything other than numbers.
fn number_list(body: &Value, key: &str) -> Option<Vec<f64>> {
    body.get(key)?
        .as_array()?
        .iter()
        .map(Value::as_f64)
        .collect()
}

/// The fields `form` and `period_end` of the filing records available
/// before `now`, by stock symbol, then by `external_id`. A record whose
/// entity maps to no stock is left out. Then, of the records of one stock and
/// `external_id`, only the later is kept. Then a kept record without `form`,
/// without `period_end`, or with a `period_end` that is not exactly a
/// `YYYY-MM-DD` date is left out; an earlier version of it is not used
/// instead.
fn filing_forms<'a>(
    store: &Store,
    cfg: &'a Config,
    now: DateTime<Utc>,
) -> Result<BTreeMap<&'a str, FilingForms>, DataError> {
    let query = RecordQuery {
        kind: RecordKind::Filing,
        entity: None,
        cut: now,
        available_from: None,
        limit: u32::MAX,
    };
    // `records_before` returns records in `available_at` order, so collecting
    // by stock and `external_id` keeps the later version.
    let latest = store
        .records_before(&query)?
        .into_iter()
        .filter_map(|record| Some((stock_symbol(cfg, &record.entity)?, record)))
        .fold(
            BTreeMap::new(),
            |mut stocks: BTreeMap<&str, BTreeMap<String, String>>, (symbol, record)| {
                let filings = stocks.entry(symbol).or_default();
                filings.insert(record.external_id, record.fields_json);
                stocks
            },
        );
    let stocks = latest
        .into_iter()
        .map(|(symbol, filings)| {
            let forms: FilingForms = filings
                .into_iter()
                .filter_map(|(external_id, fields_json)| {
                    let parsed: Result<BTreeMap<String, String>, _> =
                        serde_json::from_str(&fields_json);
                    let mut fields = parsed.ok()?;
                    let form = fields.remove("form")?;
                    let period_end = fields.remove("period_end")?;
                    let date = NaiveDate::parse_from_str(&period_end, "%Y-%m-%d").ok()?;
                    // `%Y-%m-%d` alone also reads `2024-3-31`, `+2024-03-31` and
                    // `24-03-31`; only ten characters that format back unchanged pass.
                    if period_end.len() != 10 || date.format("%Y-%m-%d").to_string() != period_end {
                        return None;
                    }
                    Some((external_id, (form, date)))
                })
                .collect();
            (symbol, forms)
        })
        .collect();
    Ok(stocks)
}

/// The document `D_2` of `current`: of `documents`, the documents of the
/// same stock in the order of `available_at` then id, the last available
/// strictly before `current` whose filing has `form` and a `period_end` 350
/// to 380 days before `period_end`.
fn prior_year_document<'a>(
    documents: &'a [ScopedDocument],
    current: &ScopedDocument,
    form: &str,
    period_end: NaiveDate,
    filings: &FilingForms,
) -> Option<&'a ScopedDocument> {
    documents.iter().rfind(|candidate| {
        if candidate.document.available_at >= current.document.available_at {
            return false;
        }
        let Some((prior_form, prior_end)) = filings.get(&candidate.external_id) else {
            return false;
        };
        let days = (period_end - *prior_end).num_days();
        prior_form == form && (PRIOR_YEAR_MIN_DAYS..=PRIOR_YEAR_MAX_DAYS).contains(&days)
    })
}

/// The `[[stocks]]` symbol of a record entity (R-734, D-138): the stock
/// whose symbol equals `entity`, else, when `entity` is a text of ASCII
/// digits, the stock whose `cik` equals it once leading zeros are removed
/// from both. `None` when no stock matches.
fn stock_symbol<'a>(cfg: &'a Config, entity: &str) -> Option<&'a str> {
    for stock in &cfg.stocks {
        if stock.symbol == entity {
            return Some(&stock.symbol);
        }
    }
    if entity.is_empty() || !entity.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    let number = entity.trim_start_matches('0');
    for stock in &cfg.stocks {
        if stock.cik.trim_start_matches('0') == number {
            return Some(&stock.symbol);
        }
    }
    None
}

/// Reads the fields `fiscal_period`, `concept`, `value` and `period_end` of
/// a fundamental record. Only `fiscal_period = "FY"` is used (S163-X09,
/// S163-X10).
fn annual_input(record: &RecordRow) -> AnnualInput {
    let parsed: Result<BTreeMap<String, String>, _> = serde_json::from_str(&record.fields_json);
    let Ok(mut fields) = parsed else {
        return AnnualInput::Unused;
    };
    if fields.get("fiscal_period").map(String::as_str) != Some("FY") {
        return AnnualInput::Unused;
    }
    let Some(concept) = fields.remove("concept") else {
        return AnnualInput::Unused;
    };
    if concept != REVENUE && concept != COST_OF_REVENUE && concept != ASSETS {
        return AnnualInput::Unused;
    }
    let value = fields
        .get("value")
        .and_then(|text| text.parse::<Decimal>().ok());
    let period_end = fields.remove("period_end");
    match (value, period_end) {
        (Some(value), Some(period_end)) => AnnualInput::Used {
            period_end,
            concept,
            value,
        },
        _ => AnnualInput::Invalid,
    }
}

/// The value, `available_at` and `inputs_sha256` of `gpa` for one period;
/// `None` when a concept is missing, `assets <= 0`, or the value does not fit
/// an `f64`. `available_at` is the latest of the three inputs.
fn gpa_of(inputs: &PeriodInputs) -> Option<(f64, DateTime<Utc>, String)> {
    let (revenue, revenue_at) = inputs.get(REVENUE)?;
    let (cost, cost_at) = inputs.get(COST_OF_REVENUE)?;
    let (assets, assets_at) = inputs.get(ASSETS)?;
    if *assets <= Decimal::ZERO {
        return None;
    }
    let ratio = revenue.checked_sub(*cost)?.checked_div(*assets)?;
    let value = ratio.to_f64()?;
    let available_at = (*revenue_at).max(*cost_at).max(*assets_at);
    let text = format!(
        "{ASSETS}={}\n{COST_OF_REVENUE}={}\n{REVENUE}={}",
        assets.normalize(),
        cost.normalize(),
        revenue.normalize()
    );
    Some((value, available_at, hex_sha256(text.as_bytes())))
}

/// `tools.doc_max_chars`, the length cap of a filing document.
fn doc_cap(cfg: &Config) -> Result<usize, DataError> {
    usize::try_from(cfg.tools.doc_max_chars)
        .map_err(|_| DataError::Invalid("tools.doc_max_chars does not fit usize".to_string()))
}

/// `agent.max_text_chars * 10`, the length cap of a headline document.
fn headline_cap(cfg: &Config) -> Result<usize, DataError> {
    let max_text_chars = usize::try_from(cfg.agent.max_text_chars)
        .map_err(|_| DataError::Invalid("agent.max_text_chars does not fit usize".to_string()))?;
    max_text_chars
        .checked_mul(HEADLINE_CAP_FACTOR)
        .ok_or_else(|| DataError::Invalid("agent.max_text_chars * 10 overflows".to_string()))
}

/// The field `text` of a record; `None` when the field is absent or the
/// stored fields are not a JSON object of strings.
fn headline_text(record: &RecordRow) -> Option<String> {
    let parsed: Result<BTreeMap<String, String>, _> = serde_json::from_str(&record.fields_json);
    match parsed {
        Ok(mut fields) => fields.remove("text"),
        Err(_) => None,
    }
}

/// The stored calendar; `None` when the store holds no session.
fn stored_calendar(store: &Store) -> Result<Option<TradingCalendar>, DataError> {
    match store.calendar() {
        Ok(calendar) => Ok(Some(calendar)),
        Err(StoreError::NotFound(_)) => Ok(None),
        Err(e) => Err(e.into()),
    }
}

/// The headline documents of the entity of `record` available strictly
/// before it, ordered by `available_at` then id; per record only the row of
/// the greatest sanitiser version (Arch 6.8 "Document readers, exact").
fn earlier_headlines(store: &Store, record: &RecordRow) -> Result<Vec<ScopedDocument>, DataError> {
    let scope = DocumentScope {
        kind: RecordKind::Headline,
        entity: Some(&record.entity),
        available_from: None,
        cut: record.available_at,
        known_by: None,
    };
    Ok(latest_versions(store.documents_of(&scope)?))
}

/// The rows of `rows` of the greatest sanitiser version of their record, in
/// their order (Arch 6.8 "Document readers, exact", Reader rule).
pub(crate) fn latest_versions(rows: Vec<ScopedDocument>) -> Vec<ScopedDocument> {
    let greatest: BTreeMap<i64, u32> = rows.iter().fold(BTreeMap::new(), |mut greatest, row| {
        let version = greatest.entry(row.document.record_id).or_insert(0);
        *version = (*version).max(row.document.sanitizer_version);
        greatest
    });
    rows.into_iter()
        .filter(|row| {
            greatest.get(&row.document.record_id) == Some(&row.document.sanitizer_version)
        })
        .collect()
}

/// The id of the first earlier document with the text hash `text_sha256`.
fn duplicate_of(earlier: &[ScopedDocument], text_sha256: &str) -> Option<i64> {
    for row in earlier {
        if row.document.text_sha256 == text_sha256 {
            return Some(row.document.id);
        }
    }
    None
}

/// Whether the novelty of `text` against its prior is below 0.75. The
/// prior is the earlier documents without `duplicate_of` whose counting
/// session is one of the five sessions before the counting session of
/// `record`. `None` when there is no calendar or `record` has no counting
/// session (R-996).
fn is_stale(
    calendar: Option<&TradingCalendar>,
    record: &RecordRow,
    text: &str,
    earlier: &[ScopedDocument],
) -> Option<bool> {
    let calendar = calendar?;
    let session = counting_session(calendar, record.available_at)?;
    let sessions = sessions_before(calendar, session);
    let prior: Vec<TermCounts> = earlier
        .iter()
        .filter(|row| row.document.duplicate_of.is_none())
        .filter(|row| {
            let counted = counting_session(calendar, row.document.available_at);
            counted.is_some_and(|day| sessions.contains(&day))
        })
        .map(|row| term_counts(&content_words(&row.document.text)))
        .collect();
    let doc = term_counts(&content_words(text));
    Some(novelty(&doc, &prior) < STALE_NOVELTY)
}

/// The up to five stored sessions before `session`, latest first.
fn sessions_before(calendar: &TradingCalendar, session: NaiveDate) -> Vec<NaiveDate> {
    let mut sessions = Vec::new();
    let mut current = session;
    while sessions.len() < PRIOR_SESSIONS {
        match calendar.prev_session(current) {
            Some(previous) => {
                sessions.push(previous);
                current = previous;
            }
            None => break,
        }
    }
    sessions
}

/// Stores `cleaned` as the document of `record`; true when a row was added.
fn put_row(
    store: &Store,
    record: &RecordRow,
    cleaned: &Cleaned,
    text_sha256: &str,
    duplicate_of: Option<i64>,
    stale: Option<bool>,
    now: DateTime<Utc>,
) -> Result<bool, DataError> {
    let document = NewDocument {
        record_id: record.id,
        sanitizer_version: SANITIZER_VERSION,
        text: &cleaned.text,
        text_sha256,
        truncated: cleaned.truncated,
        duplicate_of,
        stale,
        available_at: record.available_at,
        computed_at: now,
    };
    Ok(store.put_document(&document)?)
}

/// The lowercase hex SHA-256 of `bytes`.
fn hex_sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect()
}
