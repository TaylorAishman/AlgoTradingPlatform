//! The `run` command: build the live context and run one daily cycle.

use std::path::Path;
use std::time::Duration;

use anyhow::{anyhow, Context};
use clap::Args;
use pt_agent::agent_id::config_agent_id;
use pt_agent::run::propose;
use pt_calendar::cut::decision_session;
use pt_config::config::Config;
use pt_core::clock::{Clock, SystemClock};
use pt_data::derive::derive;
use pt_data::sestm_fit::fit_sestm_if_due;
use pt_data::snapshot::snapshot_universe;
use pt_gate::gate::{Capability, Gate};
use pt_live::context::LiveContext;
use pt_live::cycle::{run_cycle, RunStatus};
use pt_live::error::LiveError;
use pt_live::lock::acquire_run_lock;
use pt_live::slots::slot_due;
use pt_model::client::ModelClient;
use pt_ops::alert::Alerter;
use pt_shadow::{daily, slippage};
use pt_store::db::Store;

use crate::cmd_agent;
use crate::cmd_ingest;
use crate::reporting;
use crate::strategies::running_strategy;
use crate::wiring;

/// The version recorded with every run.
const CODE_VERSION: &str = env!("CARGO_PKG_VERSION");

/// Arguments of `run`.
#[derive(Debug, Args)]
pub struct RunArgs {
    /// Do nothing and exit 0 unless a weekday run slot has passed since the
    /// last started run.
    #[arg(long)]
    pub if_due: bool,
}

/// Run one cycle. Exits 0 when it ends ok, 1 when it fails, 2 when it is
/// halted and 3 when another run holds the lock.
pub fn run(args: &RunArgs) -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    wiring::require_running_strategy(&cfg)?;
    let owner = wiring::load_owner()?;
    let keys = wiring::load_keys()?;
    let _lock = match acquire_run_lock(Path::new(&cfg.run.db_path)) {
        Ok(lock) => lock,
        Err(LiveError::AlreadyRunning) => {
            wiring::log(
                "error",
                &format!("another run holds the lock on {}", cfg.run.db_path),
            );
            return Ok(3);
        }
        Err(e) => return Err(e.into()),
    };
    let store = wiring::open_store(&cfg.run.db_path)?;
    // Arch 6.10 step (a): the ingest tick runs before the slot check. A failed
    // tick, or a tick with a source that reports errors, is logged as one
    // line and the run goes on (R-763).
    if cfg.ingest.enabled {
        let ticked = cmd_ingest::tick_transports(&cfg)
            .and_then(|transports| cmd_ingest::run_tick(&cfg, &transports, &store));
        match ticked {
            Ok(reports) => {
                let failed: Vec<&str> = reports
                    .iter()
                    .filter(|r| r.errors > 0)
                    .map(|r| r.name.as_str())
                    .collect();
                if !failed.is_empty() {
                    wiring::log(
                        "error",
                        &format!("the ingest tick failed for sources: {}", failed.join(",")),
                    );
                }
            }
            Err(e) => {
                wiring::log("error", &format!("the ingest tick failed: {e}"));
            }
        }
    }
    if args.if_due {
        let last = store.runs()?.iter().map(|r| r.started_at).max();
        if !slot_due(last, SystemClock.now_utc()) {
            wiring::log("info", "not due: no run slot has passed since the last run");
            return Ok(0);
        }
    }
    let http = wiring::build_client(cfg.data.max_requests_per_minute)?;

    let alerter = Alerter::new(
        wiring::alert_webhook(owner.alert_webhook_url.clone()),
        vec![
            keys.key_id.expose().to_string(),
            keys.secret_key.expose().to_string(),
        ],
    );
    let stage = owner.stage.as_str();
    let signoff = owner.validation_signoff.clone();
    let allowlist = owner.strategy_allowlist.clone();
    let gate = Gate::new(owner);
    let strategy = running_strategy(&store, &cfg)?;
    let clock = SystemClock;

    let ctx = LiveContext {
        store: &store,
        cfg: &cfg,
        gate: &gate,
        http: &http,
        clock: &clock,
        alerter: &alerter,
        strategy: &strategy,
        code_version: CODE_VERSION,
    };
    // A cycle that errors still gets its report; the error is logged and the
    // run exits 1.
    let cycle = run_cycle(&ctx);
    if let Err(e) = &cycle {
        wiring::log("error", &format!("the cycle failed: {e}"));
    }
    // Still holding the lock: compare with the shadow, then write the report.
    // A failure here is logged and does not change the cycle's exit code.
    if let Err(e) = daily::update(&store, &cfg) {
        wiring::log("error", &format!("shadow comparison failed: {e}"));
    }
    if let Err(e) = slippage::record_slippage(&store, &cfg) {
        wiring::log("error", &format!("recording slippage failed: {e}"));
    }
    // Arch 6.10 step (b), D-160: snapshot the universe of the last completed
    // session, derive, then fit. A failure is logged and changes neither the
    // phases line nor the exit code.
    if cfg.ingest.enabled {
        let now = clock.now_utc();
        let session = store
            .calendar()
            .map_err(anyhow::Error::from)
            .and_then(|calendar| {
                decision_session(&calendar, now)
                    .ok_or_else(|| anyhow!("no completed session in the stored calendar"))
            });
        match &session {
            Ok(day) => {
                if let Err(e) = snapshot_universe(&store, &cfg, *day) {
                    wiring::log(
                        "error",
                        &format!("derive failed: snapshotting the universe: {e}"),
                    );
                }
            }
            Err(e) => {
                wiring::log(
                    "error",
                    &format!("derive failed: snapshotting the universe: {e}"),
                );
            }
        }
        if let Err(e) = derive(&store, &cfg, now) {
            wiring::log("error", &format!("derive failed: {e}"));
        }
        if let Ok(day) = session {
            if let Err(e) = fit_sestm_if_due(&store, &cfg, day, now) {
                wiring::log(
                    "error",
                    &format!("derive failed: fitting the sestm model: {e}"),
                );
            }
        }
    }
    // Arch 6.10 step (c), D-160: after (b), record the proposals of the
    // decision session when the agent is enabled, the stage allows a dry run
    // and the cycle ended ok. A failure is logged and changes neither the
    // phases line nor the exit code. D-348: a failure is an `Err` of
    // `propose`, or a proposal of the primary seed stored by this run that is
    // not `valid`; a run that only reads stored statuses logs nothing.
    let cycle_ok = matches!(&cycle, Ok(outcome) if outcome.status == RunStatus::Ok);
    if cfg.agent.enabled && cycle_ok && gate.allows(Capability::RecordDryRun).is_ok() {
        match propose_session(&store, &cfg, &allowlist, &clock) {
            Ok(Some(status)) if status != "valid" => {
                wiring::log(
                    "error",
                    &format!("agent propose stored the primary seed as {status}"),
                );
            }
            Ok(_) => {}
            Err(e) => {
                wiring::log("error", &format!("agent propose failed: {e}"));
            }
        }
    }
    if let Err(e) = reporting::write_report(&store, &cfg, stage, signoff.as_deref()) {
        wiring::log("error", &format!("writing the report failed: {e}"));
    }
    let outcome = match cycle {
        Ok(outcome) => outcome,
        Err(_) => return Ok(1),
    };
    let status = match outcome.status {
        RunStatus::Ok => "ok",
        RunStatus::Halted => "halted",
        RunStatus::DataNotReady => "data_not_ready",
        RunStatus::Failed => "failed",
    };
    println!(
        "run {} {status}: {}",
        outcome.run_id,
        outcome.phases.join(",")
    );
    match outcome.status {
        RunStatus::Failed => Ok(1),
        RunStatus::Halted => Ok(2),
        _ => Ok(0),
    }
}

/// Step (c) of `trader run` (R-762): `propose` for `decision_session(calendar,
/// now)` unless the primary seed (the first of `model.seeds`) has a stored
/// proposal for that session. Returns the status this run stored for the
/// primary seed, or `None` when it called no `propose` or stored no proposal
/// of that seed.
fn propose_session(
    store: &Store,
    cfg: &Config,
    allowlist: &[String],
    clock: &dyn Clock,
) -> anyhow::Result<Option<String>> {
    let calendar = store.calendar().context("calendar")?;
    let session = decision_session(&calendar, clock.now_utc())
        .ok_or_else(|| anyhow!("no completed session in the stored calendar"))?;
    let id = config_agent_id(cfg)?;
    let primary = cfg.model.seeds.first().and_then(|s| i64::try_from(*s).ok());
    let primary_stored = store
        .proposals(&id)
        .context("proposals")?
        .iter()
        .any(|p| p.session == session && Some(p.seed) == primary);
    if primary_stored {
        return Ok(None);
    }
    let timeout = Duration::from_secs(u64::from(cfg.model.timeout_secs));
    let model = ModelClient::new(&cfg.model.endpoint, &cfg.model.path, timeout)
        .context("model.endpoint")?;
    let views = cmd_agent::view_loader(store, cfg);
    let report = propose(store, cfg, &model, &views, allowlist, session, clock)?;
    let status = report
        .outcomes
        .into_iter()
        .find(|(seed, _)| Some(*seed) == primary)
        .map(|(_, status)| status);
    Ok(status)
}
