//! Backtest runner: the request, the trial hash that identifies a trial, and the
//! research run that is stored.

use std::collections::{BTreeMap, BTreeSet};
use std::fmt::Write as _;
use std::sync::Arc;

use chrono::NaiveDate;
use pt_agent::context::tool_context;
use pt_calendar::calendar::TradingCalendar;
use pt_calendar::schedule::monthly_schedule;
use pt_config::config::Config;
use pt_config::hash::config_hash;
use pt_core::clock::Clock;
use pt_core::types::{Adjustment, PriceBasis, Symbol};
use pt_data::view::StoreView;
use pt_engine::decision::{params_from_config, DecisionParams};
use pt_engine::schedule::run_backtest;
use pt_engine::simulate::{SimConfig, SimResult};
use pt_stats::descriptive::returns_from_equity;
use pt_stats::perf::{annualized_sharpe, annualized_vol, cagr, max_drawdown, sharpe};
use pt_store::db::Store;
use pt_store::ops::{BacktestSave, TrialRow};
use pt_strategy::registry::{self, UniverseKind};
use pt_strategy::strategy::Strategy;
use pt_strategy::{benchmark, tsmom};
use rust_decimal::prelude::ToPrimitive;
use rust_decimal::Decimal;
use sha2::{Digest, Sha256};

use crate::error::ValidateError;

/// What to backtest: one strategy over an inclusive date range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BacktestRequest {
    pub strategy: String,
    pub from: NaiveDate,
    pub to: NaiveDate,
    pub initial_capital: Decimal,
}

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

/// The lowercase hex SHA-256 of everything that changes a backtest result: the request,
/// the strategy parameters, the universe, the research costs, sizing, risk, the data
/// feed, and the symbol and sic of each `[[stocks]]` entry when there is one. Paths,
/// signoff thresholds, the starting capital and the cik of a stock are left out: none of
/// them changes which trial this is.
pub fn trial_hash(cfg: &Config, req: &BacktestRequest, params: &str) -> String {
    let mut o = String::new();
    text(&mut o, "strategy", &req.strategy);
    text(&mut o, "params", params);
    line(&mut o, "from", req.from);
    line(&mut o, "to", req.to);

    // The starting capital is not hashed (R-367). This fixed line is what the hash held
    // at the original capital, so trial hashes registered before the change stay valid.
    line(&mut o, "initial_capital", 100000);

    text(&mut o, "data.feed", &cfg.data.feed);

    let c = &cfg.cost.research;
    dec(&mut o, "cost.spread_bps", c.spread_bps);
    dec(&mut o, "cost.fee_bps", c.fee_bps);
    dec(&mut o, "cost.impact_coeff", c.impact_coeff);
    dec(&mut o, "cost.borrow_bps_annual", c.borrow_bps_annual);

    let s = &cfg.strategy;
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
    dec(&mut o, "risk.cash_tolerance", r.cash_tolerance);

    line(&mut o, "universe.len", cfg.universe.len());
    for (i, inst) in cfg.universe.iter().enumerate() {
        text(&mut o, &format!("universe.{i}.symbol"), &inst.symbol);
        line(
            &mut o,
            &format!("universe.{i}.asset_class"),
            format!("{:?}", inst.asset_class),
        );
        line(&mut o, &format!("universe.{i}.shortable"), inst.shortable);
    }

    // The stocks lines are written only when there is an entry, so a config without
    // `[[stocks]]` keeps its registered hash (R-1012). The cik is not hashed (D-329).
    if !cfg.stocks.is_empty() {
        line(&mut o, "stocks.len", cfg.stocks.len());
        for (i, stock) in cfg.stocks.iter().enumerate() {
            text(&mut o, &format!("stocks.{i}.symbol"), &stock.symbol);
            line(&mut o, &format!("stocks.{i}.sic"), stock.sic);
        }
    }

    let digest = Sha256::digest(o.as_bytes());
    let mut hex = String::with_capacity(64);
    for b in digest {
        let _ = write!(hex, "{b:02x}");
    }
    hex
}

/// Summary statistics of a backtest.
#[derive(Debug, Clone, PartialEq)]
pub struct Metrics {
    pub sharpe: f64,
    pub cagr: f64,
    pub vol: f64,
    pub max_drawdown: f64,
    pub turnover: f64,
    pub cost_total: Decimal,
    pub borrow_total: Decimal,
    pub n_obs: usize,
}

fn to_f64(d: Decimal) -> Result<f64, ValidateError> {
    d.to_f64()
        .ok_or_else(|| ValidateError::Invalid(format!("{d} does not fit in f64")))
}

/// The daily excess returns of dated `equity` over the risk-free closes. Each equity date
/// is looked up in `rf_closes` by date; a date with no close is an error. The two series
/// are never paired by position.
pub(crate) fn excess_returns(
    equity: &[(NaiveDate, Decimal)],
    rf_symbol: &str,
    rf_closes: &BTreeMap<NaiveDate, f64>,
) -> Result<Vec<f64>, ValidateError> {
    let eq = equity
        .iter()
        .map(|(_, e)| to_f64(*e))
        .collect::<Result<Vec<_>, _>>()?;
    let rf = equity
        .iter()
        .map(|(d, _)| {
            rf_closes
                .get(d)
                .copied()
                .ok_or_else(|| ValidateError::Invalid(format!("no {rf_symbol} close on {d}")))
        })
        .collect::<Result<Vec<_>, _>>()?;
    Ok(returns_from_equity(&eq)
        .iter()
        .zip(returns_from_equity(&rf))
        .map(|(r, b)| r - b)
        .collect())
}

/// The adjusted closes of the config's risk-free symbol by date, from `from` to `to`
/// inclusive, on the config's feed with no as-of cut.
pub(crate) fn risk_free_closes(
    store: &Store,
    cfg: &Config,
    from: NaiveDate,
    to: NaiveDate,
) -> Result<BTreeMap<NaiveDate, f64>, ValidateError> {
    let rf_sym = symbol(&cfg.strategy.risk_free_symbol)?;
    store
        .bars_asof(&rf_sym, Adjustment::All, &cfg.data.feed, from, to, None)?
        .iter()
        .map(|b| Ok((b.date, to_f64(b.close.value())?)))
        .collect()
}

impl Metrics {
    /// The metrics of `result`. `rf_closes` are the closes of the risk-free instrument
    /// `rf_symbol` by date; they are aligned to the equity dates, and a missing close is an
    /// error. Sharpe is taken on the excess return, which is returned with the metrics.
    /// Sharpe, volatility, CAGR and turnover are annualised with `periods_per_year`.
    fn from_result(
        result: &SimResult,
        rf_symbol: &str,
        rf_closes: &BTreeMap<NaiveDate, f64>,
        periods_per_year: f64,
    ) -> Result<(Metrics, Vec<f64>), ValidateError> {
        let equity = result
            .equity
            .iter()
            .map(|(_, e)| to_f64(*e))
            .collect::<Result<Vec<_>, _>>()?;
        let rets = returns_from_equity(&equity);
        let excess = excess_returns(&result.equity, rf_symbol, rf_closes)?;
        let turnover = if equity.is_empty() || rets.is_empty() {
            0.0
        } else {
            let mean_eq = equity.iter().sum::<f64>() / equity.len() as f64;
            let years = rets.len() as f64 / periods_per_year;
            to_f64(result.traded_notional)? / mean_eq / years
        };
        let metrics = Metrics {
            sharpe: annualized_sharpe(&excess, periods_per_year),
            cagr: cagr(&equity, periods_per_year),
            vol: annualized_vol(&rets, periods_per_year),
            max_drawdown: max_drawdown(&equity),
            turnover,
            cost_total: result.cost_total,
            borrow_total: result.borrow_total,
            n_obs: rets.len(),
        };
        Ok((metrics, excess))
    }
}

/// A stored research backtest.
#[derive(Debug, Clone, PartialEq)]
pub struct BacktestOutcome {
    pub run_id: i64,
    pub trial_hash: String,
    pub metrics: Metrics,
    pub result: SimResult,
}

fn symbol(s: &str) -> Result<Symbol, ValidateError> {
    Symbol::new(s).map_err(|e| ValidateError::Invalid(format!("symbol {s:?}: {e}")))
}

/// What a run needs before it simulates, shared by the research run and the cross-check.
pub(crate) struct Setup {
    pub cal: Arc<TradingCalendar>,
    pub universe: Vec<Symbol>,
    pub shortable: BTreeSet<Symbol>,
    pub risk_free: Symbol,
    pub strategy: Box<dyn Strategy>,
    pub view: StoreView,
    pub params: DecisionParams,
}

impl Setup {
    /// The calendar, universe, strategy, adjusted-price view and parameters for `req`.
    pub(crate) fn build(
        store: &Store,
        cfg: &Config,
        req: &BacktestRequest,
    ) -> Result<Setup, ValidateError> {
        let cal = Arc::new(store.calendar()?);
        let universe = cfg
            .universe
            .iter()
            .map(|i| symbol(&i.symbol))
            .collect::<Result<Vec<_>, _>>()?;
        let shortable: BTreeSet<Symbol> = cfg
            .universe
            .iter()
            .zip(&universe)
            .filter(|(i, _)| i.shortable)
            .map(|(_, s)| s.clone())
            .collect();
        let risk_free = symbol(&cfg.strategy.risk_free_symbol)?;
        // `tsmom` and `benchmark` are the landed names of two registry IDs (R-846).
        let id = match req.strategy.as_str() {
            "tsmom" => tsmom::ID,
            "benchmark" => benchmark::ID,
            other => other,
        };
        if registry::kind(id).is_none() {
            return Err(ValidateError::Invalid(format!(
                "unknown strategy {:?}",
                req.strategy
            )));
        }
        let ctx = tool_context(cfg, Arc::clone(&cal))
            .map_err(|e| ValidateError::Invalid(format!("tool context: {e}")))?;
        let strategy = registry::build(id, &ctx)
            .map_err(|e| ValidateError::Invalid(format!("strategy {id:?}: {e}")))?;
        let mut symbols = universe.clone();
        if !symbols.contains(&risk_free) {
            symbols.push(risk_free.clone());
        }
        let view = StoreView::load(store, &symbols, &cfg.data.feed, PriceBasis::Adjusted, None)?;
        let params = params_from_config(cfg);
        Ok(Setup {
            cal,
            universe,
            shortable,
            risk_free,
            strategy,
            view,
            params,
        })
    }
}

/// Where a run's starting capital came from.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CapitalSource {
    Flag,
    Account,
    Config,
}

impl CapitalSource {
    /// The name stored with the run.
    pub fn as_str(self) -> &'static str {
        match self {
            CapitalSource::Flag => "flag",
            CapitalSource::Account => "account",
            CapitalSource::Config => "config",
        }
    }
}

/// Run `req` on adjusted prices with the research cost profile, store its equity and
/// register it as a trial. The capital is recorded with source `config`.
pub fn run_and_record(
    store: &Store,
    cfg: &Config,
    req: &BacktestRequest,
    clock: &dyn Clock,
) -> Result<BacktestOutcome, ValidateError> {
    run_and_record_with(store, cfg, req, CapitalSource::Config, clock)
}

/// Like `run_and_record`, and stores the starting capital with the stated `source`.
pub fn run_and_record_with(
    store: &Store,
    cfg: &Config,
    req: &BacktestRequest,
    source: CapitalSource,
    clock: &dyn Clock,
) -> Result<BacktestOutcome, ValidateError> {
    let Setup {
        cal,
        universe,
        shortable,
        risk_free: rf_sym,
        strategy,
        view,
        params,
    } = Setup::build(store, cfg, req)?;
    let sim = SimConfig {
        start: req.from,
        end: req.to,
        initial_capital: req.initial_capital,
        cost: cfg.cost.research,
        limits: params.limits.clone(),
        universe,
    };
    let schedule = monthly_schedule(&cal, req.from, req.to);
    let result = run_backtest(
        &sim,
        &schedule,
        &shortable,
        strategy.as_ref(),
        &view,
        &cal,
        &params,
    )?;

    let rf_closes = risk_free_closes(store, cfg, req.from, req.to)?;
    let periods_per_year = f64::from(cfg.stats.periods_per_year);
    let (metrics, excess) =
        Metrics::from_result(&result, rf_sym.as_str(), &rf_closes, periods_per_year)?;

    let n_obs = u32::try_from(excess.len())
        .map_err(|_| ValidateError::Invalid("too many observations".into()))?;
    let hash = trial_hash(cfg, req, &strategy.params_canonical());
    let cfg_hash = config_hash(cfg);
    // A `Stock` tool runs on today's constituents, not a historical list (D-139, R-847).
    let family = match registry::kind(strategy.id()) {
        Some(UniverseKind::Stock) => format!("{}+survivorship-biased", strategy.id()),
        _ => strategy.id().to_string(),
    };
    let run = BacktestSave {
        family: &family,
        trial_hash: &hash,
        config_hash: &cfg_hash,
        initial_capital: req.initial_capital,
        capital_source: source.as_str(),
        equity: &result.equity,
        at: clock.now_utc(),
    };
    // A repeat of the same family and hash counts as another run, not another trial.
    let trial = TrialRow {
        family: family.clone(),
        trial_hash: hash.clone(),
        sharpe: sharpe(&excess),
        n_obs,
        runs: 1,
    };
    // One transaction: a stop cannot leave a run whose trial is not counted.
    let run_id = store.save_backtest_and_register(&run, &trial)?;
    Ok(BacktestOutcome {
        run_id,
        trial_hash: hash,
        metrics,
        result,
    })
}
