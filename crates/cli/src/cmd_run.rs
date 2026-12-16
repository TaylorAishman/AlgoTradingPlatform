//! The `run` command: build the live context and run one daily cycle.

use std::path::Path;

use anyhow::anyhow;
use clap::Args;
use pt_calendar::cut::decision_session;
use pt_core::clock::{Clock, SystemClock};
use pt_data::derive::derive;
use pt_data::sestm_fit::fit_sestm_if_due;
use pt_data::snapshot::snapshot_universe;
use pt_gate::gate::Gate;
use pt_live::context::LiveContext;
use pt_live::cycle::{run_cycle, RunStatus};
use pt_live::error::LiveError;
use pt_live::lock::acquire_run_lock;
use pt_live::slots::slot_due;
use pt_ops::alert::Alerter;
use pt_shadow::{daily, slippage};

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
    // tick is logged and the run goes on.
    if cfg.ingest.enabled {
        let ticked = cmd_ingest::tick_transports(&cfg)
            .and_then(|transports| cmd_ingest::run_tick(&cfg, &transports, &store));
        if let Err(e) = ticked {
            wiring::log("error", &format!("the ingest tick failed: {e}"));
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
                    wiring::log("error", &format!("snapshotting the universe failed: {e}"));
                }
            }
            Err(e) => {
                wiring::log("error", &format!("snapshotting the universe failed: {e}"));
            }
        }
        if let Err(e) = derive(&store, &cfg, now) {
            wiring::log("error", &format!("deriving failed: {e}"));
        }
        if let Ok(day) = session {
            if let Err(e) = fit_sestm_if_due(&store, &cfg, day, now) {
                wiring::log("error", &format!("fitting the sestm model failed: {e}"));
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
