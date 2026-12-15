//! Fits the SESTM text model when one is due (architecture 6.4, 6.8).

use std::collections::{BTreeMap, BTreeSet};

use chrono::{DateTime, Datelike, NaiveDate, Utc};
use pt_calendar::cut::{counting_session, session_cut};
use pt_config::config::Config;
use pt_core::types::{Adjustment, Symbol};
use pt_store::db::Store;
use pt_store::error::StoreError;
use pt_store::pit::{DocumentScope, NewTextModel, RecordKind, ScopedDocument};
use pt_text::error::TextError;
use pt_text::sestm::{sestm_fit, SestmParams};
use pt_text::tf::{term_counts, TermCounts};
use pt_text::tokens::content_words;
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use serde_json::json;

use crate::derive::{latest_versions, tagged_stock, SESTM_MODEL_NAME};
use crate::error::DataError;

/// Fits and stores the model `sestm` fitted through `session` when one is due
/// (Arch 6.8 "SESTM training set"; R-731; S167-X04, S167-X06, D-151): no model
/// fitted through `session` or earlier is of the month of `session`, and the
/// training set holds at least `tools.sestm_min_articles` articles. Returns
/// true when a model was stored; false when none is due or the fit refuses
/// with `TooFewArticles`.
pub fn fit_sestm_if_due(
    store: &Store,
    cfg: &Config,
    session: NaiveDate,
    now: DateTime<Utc>,
) -> Result<bool, DataError> {
    let invalid = |what: &str| DataError::Invalid(format!("sestm fit: {what}"));
    let after = session.succ_opt().ok_or_else(|| invalid("no next date"))?;
    if let Some(latest) = store.text_model_before(SESTM_MODEL_NAME, after, None)? {
        let fitted = latest.fitted_through;
        if (fitted.year(), fitted.month()) == (session.year(), session.month()) {
            return Ok(false);
        }
    }
    let articles = training_set(store, cfg, session)?;
    let min_articles = usize::try_from(cfg.tools.sestm_min_articles)
        .map_err(|_| invalid("sestm_min_articles does not fit usize"))?;
    if articles.len() < min_articles {
        return Ok(false);
    }
    let params = SestmParams {
        words_per_side: usize::try_from(cfg.tools.sestm_words_per_side)
            .map_err(|_| invalid("sestm_words_per_side does not fit usize"))?,
        kappa_quantile: (cfg.tools.sestm_kappa_quantile.to_f64())
            .ok_or_else(|| invalid("sestm_kappa_quantile does not fit f64"))?,
        lambda: (cfg.tools.sestm_lambda.to_f64())
            .ok_or_else(|| invalid("sestm_lambda does not fit f64"))?,
    };
    let model = match sestm_fit(&articles, &params) {
        Ok(model) => model,
        Err(TextError::TooFewArticles) => return Ok(false),
        Err(e) => return Err(invalid(&e.to_string())),
    };
    let body = json!({"words": model.words, "o_plus": model.o_plus, "o_minus": model.o_minus});
    let n_articles = u32::try_from(articles.len()).map_err(|_| invalid("too many articles"))?;
    let stored = store.put_text_model(&NewTextModel {
        name: SESTM_MODEL_NAME,
        version: 1,
        fitted_through: session,
        params_json: "{}",
        body_json: &body.to_string(),
        n_articles,
        created_at: now,
    })?;
    Ok(stored)
}

/// The articles of the fit of `session` (Arch 6.8 "Document readers, exact",
/// row SESTM training set): each headline document tagged with exactly one
/// stock and available before the cut of `u`, the second session before
/// `session`, duplicates included (R-731 fits ten articles of two texts).
/// Its counts are `term_counts(content_words(text))`; its label is
/// `c(t+1) / c(t-2) - 1` on the `Adjustment::All` closes of `data.feed`, `t`
/// being its counting session; without both closes it is left out. No
/// calendar or no session `u`: no article.
fn training_set(
    store: &Store,
    cfg: &Config,
    session: NaiveDate,
) -> Result<Vec<(TermCounts, f64)>, DataError> {
    let calendar = match store.calendar() {
        Ok(calendar) => calendar,
        Err(StoreError::NotFound(_)) => return Ok(Vec::new()),
        Err(e) => return Err(e.into()),
    };
    let u = calendar
        .prev_session(session)
        .and_then(|s| calendar.prev_session(s));
    let Some(cut) = u.and_then(session_cut) else {
        return Ok(Vec::new());
    };
    let scope = DocumentScope {
        kind: RecordKind::Headline,
        entity: None,
        available_from: None,
        cut,
        known_by: None,
    };
    let rows = latest_versions(store.documents_of(&scope)?);
    let tagged: Vec<(&str, &ScopedDocument)> = rows
        .iter()
        .filter_map(|row| Some((tagged_stock(cfg, &row.fields_json)?, row)))
        .collect();
    let symbols: BTreeSet<&str> = tagged.iter().map(|(symbol, _)| *symbol).collect();
    let first = NaiveDate::from_ymd_opt(1, 1, 1)
        .ok_or_else(|| DataError::Invalid("no first bar date".into()))?;
    let closes = symbols
        .into_iter()
        .map(|symbol| {
            let ticker = Symbol::new(symbol).map_err(|e| DataError::Invalid(e.to_string()))?;
            let bars = store.bars_asof(
                &ticker,
                Adjustment::All,
                &cfg.data.feed,
                first,
                session,
                None,
            )?;
            let by_date: BTreeMap<NaiveDate, Decimal> = bars
                .into_iter()
                .map(|bar| (bar.date, bar.close.value()))
                .collect();
            Ok((symbol, by_date))
        })
        .collect::<Result<BTreeMap<&str, BTreeMap<NaiveDate, Decimal>>, DataError>>()?;
    Ok(tagged
        .into_iter()
        .filter_map(|(symbol, row)| {
            let t = counting_session(&calendar, row.document.available_at)?;
            let before = calendar.prev_session(calendar.prev_session(t)?)?;
            let after = calendar.next_session(t)?;
            let stock = closes.get(symbol)?;
            let ratio = stock.get(&after)?.checked_div(*stock.get(&before)?)?;
            let y = (ratio - Decimal::ONE).to_f64()?;
            Some((term_counts(&content_words(&row.document.text)), y))
        })
        .collect())
}
