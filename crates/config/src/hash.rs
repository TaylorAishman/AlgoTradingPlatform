//! A stable hash of the parsed configuration. It depends on values only.

use std::fmt::Write as _;

use pt_core::cost::CostSpec;
use rust_decimal::Decimal;
use sha2::{Digest, Sha256};

use crate::agent::{AgentCfg, ModelCfg, ToolsCfg};
use crate::config::{AssetClass, Config};
use crate::sources::{ForEach, Format, IngestCfg, RecordKind, SourceCfg, StockCfg, Transport};

fn line(out: &mut String, key: &str, value: impl std::fmt::Display) {
    // Writing to a String cannot fail.
    let _ = writeln!(out, "{key}={value}");
}

fn text(out: &mut String, key: &str, value: &str) {
    // Debug quoting escapes newlines and quotes, so values cannot forge keys.
    line(out, key, format!("{value:?}"));
}

fn dec(out: &mut String, key: &str, value: Decimal) {
    line(out, key, value.normalize());
}

fn cost(out: &mut String, prefix: &str, spec: &CostSpec) {
    dec(out, &format!("{prefix}.spread_bps"), spec.spread_bps);
    dec(out, &format!("{prefix}.fee_bps"), spec.fee_bps);
    dec(out, &format!("{prefix}.impact_coeff"), spec.impact_coeff);
    dec(
        out,
        &format!("{prefix}.borrow_bps_annual"),
        spec.borrow_bps_annual,
    );
}

/// Writes `key=value` only when `value` differs from `default` (D-137).
fn line_if<T: std::fmt::Display + PartialEq>(out: &mut String, key: &str, value: T, default: T) {
    if value != default {
        line(out, key, value);
    }
}

fn text_if(out: &mut String, key: &str, value: &str, default: &str) {
    if value != default {
        text(out, key, value);
    }
}

fn dec_if(out: &mut String, key: &str, value: Decimal, default: Decimal) {
    if value != default {
        dec(out, key, value);
    }
}

fn transport_name(t: Transport) -> &'static str {
    match t {
        Transport::Http => "http",
        Transport::Alpaca => "alpaca",
        Transport::File => "file",
    }
}

fn for_each_name(f: ForEach) -> &'static str {
    match f {
        ForEach::Once => "once",
        ForEach::Symbol => "symbol",
        ForEach::Stock => "stock",
        ForEach::Series => "series",
        ForEach::Record => "record",
    }
}

fn format_name(f: Format) -> &'static str {
    match f {
        Format::JsonRows => "json_rows",
        Format::JsonColumns => "json_columns",
        Format::Csv => "csv",
        Format::Document => "document",
    }
}

fn record_kind_name(k: RecordKind) -> &'static str {
    match k {
        RecordKind::Observation => "observation",
        RecordKind::Filing => "filing",
        RecordKind::Fundamental => "fundamental",
        RecordKind::Headline => "headline",
        RecordKind::Event => "event",
        RecordKind::Document => "document",
    }
}

fn class_name(class: AssetClass) -> &'static str {
    match class {
        AssetClass::Equity => "equity",
        AssetClass::Treasury => "treasury",
        AssetClass::Credit => "credit",
        AssetClass::Commodity => "commodity",
        AssetClass::Currency => "currency",
        AssetClass::RealEstate => "real_estate",
    }
}

/// The canonical text: fixed field order, one `key=value` per line, decimals normalised.
fn canonical(cfg: &Config) -> String {
    let mut o = String::new();
    text(&mut o, "run.db_path", &cfg.run.db_path);
    text(&mut o, "run.output_dir", &cfg.run.output_dir);

    text(&mut o, "data.feed", &cfg.data.feed);
    line(&mut o, "data.start", cfg.data.start);
    line(
        &mut o,
        "data.max_requests_per_minute",
        cfg.data.max_requests_per_minute,
    );

    let s = &cfg.strategy;
    text(&mut o, "strategy.id", &s.id);
    let lookbacks: Vec<String> = s.lookback_months.iter().map(u32::to_string).collect();
    line(
        &mut o,
        "strategy.lookback_months",
        format!("[{}]", lookbacks.join(",")),
    );
    text(&mut o, "strategy.risk_free_symbol", &s.risk_free_symbol);
    line(&mut o, "strategy.vol_com_days", s.vol_com_days);
    line(&mut o, "strategy.vol_annualization", s.vol_annualization);
    line(&mut o, "strategy.vol_min_obs", s.vol_min_obs);
    line(&mut o, "strategy.vol_max_obs", s.vol_max_obs);

    dec(&mut o, "sizing.target_vol", cfg.sizing.target_vol);
    dec(&mut o, "sizing.max_weight", cfg.sizing.max_weight);
    dec(&mut o, "sizing.max_gross", cfg.sizing.max_gross);

    let r = &cfg.risk;
    dec(&mut o, "risk.max_order_notional", r.max_order_notional);
    dec(&mut o, "risk.daily_loss_limit", r.daily_loss_limit);
    dec(&mut o, "risk.max_drawdown", r.max_drawdown);
    line(
        &mut o,
        "risk.max_rebalance_delay_sessions",
        r.max_rebalance_delay_sessions,
    );
    line(
        &mut o,
        "risk.min_minutes_before_close",
        r.min_minutes_before_close,
    );
    dec(&mut o, "risk.cash_tolerance", r.cash_tolerance);

    line(&mut o, "stats.periods_per_year", cfg.stats.periods_per_year);
    line(&mut o, "stats.pbo_partitions", cfg.stats.pbo_partitions);

    cost(&mut o, "cost.research", &cfg.cost.research);
    cost(&mut o, "cost.shadow", &cfg.cost.shadow);

    let g = &cfg.signoff;
    line(&mut o, "signoff.min_sessions", g.min_sessions);
    line(&mut o, "signoff.min_rebalances", g.min_rebalances);
    line(&mut o, "signoff.min_fills", g.min_fills);
    line(
        &mut o,
        "signoff.max_replay_mismatches",
        g.max_replay_mismatches,
    );
    line(
        &mut o,
        "signoff.max_reconciliation_breaks",
        g.max_reconciliation_breaks,
    );
    line(&mut o, "signoff.max_missed_sessions", g.max_missed_sessions);
    line(&mut o, "signoff.max_late_rebalances", g.max_late_rebalances);
    dec(
        &mut o,
        "signoff.slippage_tolerance_bps",
        g.slippage_tolerance_bps,
    );
    dec(&mut o, "signoff.max_mean_diff_bps", g.max_mean_diff_bps);
    dec(&mut o, "signoff.max_abs_diff_bps", g.max_abs_diff_bps);

    line(&mut o, "universe.len", cfg.universe.len());
    for (i, inst) in cfg.universe.iter().enumerate() {
        text(&mut o, &format!("universe.{i}.symbol"), &inst.symbol);
        line(
            &mut o,
            &format!("universe.{i}.asset_class"),
            class_name(inst.asset_class),
        );
        line(&mut o, &format!("universe.{i}.shortable"), inst.shortable);
    }

    // Keys added after the landed ones: a line only when off the default (D-137).
    ingest(&mut o, &cfg.ingest);
    sources(&mut o, &cfg.sources);
    stocks(&mut o, &cfg.stocks);
    model(&mut o, &cfg.model);
    agent(&mut o, &cfg.agent);
    tools(&mut o, &cfg.tools);
    o
}

fn ingest(o: &mut String, c: &IngestCfg) {
    let d = IngestCfg::default();
    line_if(o, "ingest.enabled", c.enabled, d.enabled);
    text_if(o, "ingest.user_agent", &c.user_agent, &d.user_agent);
    line_if(o, "ingest.timeout_secs", c.timeout_secs, d.timeout_secs);
    line_if(
        o,
        "ingest.max_body_bytes",
        c.max_body_bytes,
        d.max_body_bytes,
    );
    text_if(
        o,
        "ingest.time_zone_default",
        &c.time_zone_default,
        &d.time_zone_default,
    );
}

/// Every field of every source, in file order; nothing when the list is empty.
fn sources(o: &mut String, list: &[SourceCfg]) {
    if list.is_empty() {
        return;
    }
    line(o, "sources.len", list.len());
    for (i, s) in list.iter().enumerate() {
        text(o, &format!("sources.{i}.name"), &s.name);
        line(
            o,
            &format!("sources.{i}.transport"),
            transport_name(s.transport),
        );
        text(o, &format!("sources.{i}.host"), &s.host);
        text(o, &format!("sources.{i}.request"), &s.request);
        line(
            o,
            &format!("sources.{i}.for_each"),
            for_each_name(s.for_each),
        );
        text(o, &format!("sources.{i}.of"), &s.of);
        // Debug quoting of each element, as in `text`.
        line(o, &format!("sources.{i}.series"), format!("{:?}", s.series));
        line(o, &format!("sources.{i}.format"), format_name(s.format));
        line(
            o,
            &format!("sources.{i}.record_kind"),
            record_kind_name(s.record_kind),
        );
        text(o, &format!("sources.{i}.rows"), &s.rows);
        line(o, &format!("sources.{i}.fields.len"), s.fields.len());
        for (name, pointer) in &s.fields {
            text(o, &format!("sources.{i}.fields.{name:?}"), pointer);
        }
        line(
            o,
            &format!("sources.{i}.min_interval_minutes"),
            s.min_interval_minutes,
        );
        line(
            o,
            &format!("sources.{i}.max_requests_per_minute"),
            s.max_requests_per_minute,
        );
        text(o, &format!("sources.{i}.auth_header"), &s.auth_header);
        text(o, &format!("sources.{i}.secret"), &s.secret);
        line(o, &format!("sources.{i}.lookback_days"), s.lookback_days);
    }
}

/// Every field of every stock, in file order; nothing when the list is empty.
fn stocks(o: &mut String, list: &[StockCfg]) {
    if list.is_empty() {
        return;
    }
    line(o, "stocks.len", list.len());
    for (i, s) in list.iter().enumerate() {
        text(o, &format!("stocks.{i}.symbol"), &s.symbol);
        text(o, &format!("stocks.{i}.cik"), &s.cik);
        line(o, &format!("stocks.{i}.sic"), s.sic);
    }
}

fn model(o: &mut String, c: &ModelCfg) {
    let d = ModelCfg::default();
    text_if(o, "model.endpoint", &c.endpoint, &d.endpoint);
    text_if(o, "model.path", &c.path, &d.path);
    text_if(o, "model.name", &c.name, &d.name);
    text_if(
        o,
        "model.weights_sha256",
        &c.weights_sha256,
        &d.weights_sha256,
    );
    if let Some(date) = c.training_cutoff {
        line(o, "model.training_cutoff", date);
    }
    dec_if(o, "model.temperature", c.temperature, d.temperature);
    if c.seeds != d.seeds {
        let seeds: Vec<String> = c.seeds.iter().map(u64::to_string).collect();
        line(o, "model.seeds", format!("[{}]", seeds.join(",")));
    }
    line_if(o, "model.max_tokens", c.max_tokens, d.max_tokens);
    line_if(o, "model.timeout_secs", c.timeout_secs, d.timeout_secs);
}

fn agent(o: &mut String, c: &AgentCfg) {
    let d = AgentCfg::default();
    line_if(o, "agent.enabled", c.enabled, d.enabled);
    if c.tools != d.tools {
        // Debug quoting of each element, as in `text`.
        line(o, "agent.tools", format!("{:?}", c.tools));
    }
    line_if(
        o,
        "agent.max_tool_calls",
        c.max_tool_calls,
        d.max_tool_calls,
    );
    line_if(
        o,
        "agent.max_bundle_bytes",
        c.max_bundle_bytes,
        d.max_bundle_bytes,
    );
    line_if(
        o,
        "agent.max_text_chars",
        c.max_text_chars,
        d.max_text_chars,
    );
    line_if(
        o,
        "agent.price_sessions",
        c.price_sessions,
        d.price_sessions,
    );
    line_if(
        o,
        "agent.signoff_min_sessions",
        c.signoff_min_sessions,
        d.signoff_min_sessions,
    );
    dec_if(
        o,
        "agent.signoff_max_invalid_fraction",
        c.signoff_max_invalid_fraction,
        d.signoff_max_invalid_fraction,
    );
}

fn tools(o: &mut String, c: &ToolsCfg) {
    let d = ToolsCfg::default();
    dec_if(
        o,
        "tools.trend_ema_alpha",
        c.trend_ema_alpha,
        d.trend_ema_alpha,
    );
    line_if(
        o,
        "tools.trend_ema_months",
        c.trend_ema_months,
        d.trend_ema_months,
    );
    line_if(o, "tools.pairs_count", c.pairs_count, d.pairs_count);
    dec_if(
        o,
        "tools.pairs_entry_sigmas",
        c.pairs_entry_sigmas,
        d.pairs_entry_sigmas,
    );
    line_if(
        o,
        "tools.sestm_words_per_side",
        c.sestm_words_per_side,
        d.sestm_words_per_side,
    );
    dec_if(
        o,
        "tools.sestm_kappa_quantile",
        c.sestm_kappa_quantile,
        d.sestm_kappa_quantile,
    );
    dec_if(o, "tools.sestm_lambda", c.sestm_lambda, d.sestm_lambda);
    line_if(
        o,
        "tools.sestm_min_articles",
        c.sestm_min_articles,
        d.sestm_min_articles,
    );
    line_if(
        o,
        "tools.sestm_long_short",
        c.sestm_long_short,
        d.sestm_long_short,
    );
    dec_if(o, "tools.bocpd_lambda", c.bocpd_lambda, d.bocpd_lambda);
    dec_if(o, "tools.bocpd_a", c.bocpd_a, d.bocpd_a);
    dec_if(o, "tools.bocpd_b", c.bocpd_b, d.bocpd_b);
    line_if(o, "tools.doc_max_chars", c.doc_max_chars, d.doc_max_chars);
}

/// The lowercase hex SHA-256 of the canonical form of `cfg`.
pub fn config_hash(cfg: &Config) -> String {
    let digest = Sha256::digest(canonical(cfg).as_bytes());
    let mut hex = String::with_capacity(64);
    for b in digest {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}
