//! The `trader` binary: argument parsing and wiring only.

mod cli;
mod cmd_agent;
mod cmd_backtest;
mod cmd_capture;
mod cmd_config;
mod cmd_data;
mod cmd_ingest;
mod cmd_kill;
mod cmd_ops;
mod cmd_run;
mod cmd_tools;
mod cmd_validate;
mod reporting;
mod strategies;
mod wiring;

use std::process::ExitCode;

use clap::Parser;

use cli::{AgentCmd, CalendarCmd, Cli, Command, DataCmd, IngestCmd, UniverseCmd};
use pt_gate::owner::Stage;

/// Exit code for a command the operating stage forbids.
const EXIT_STAGE_FORBIDS: i32 = 4;

/// The minimum stage of each command, with the name it is reported under.
/// `None` means any stage may run it.
fn minimum_stage(command: &Command) -> Option<(&'static str, Stage)> {
    match command {
        Command::Calendar {
            action: CalendarCmd::Sync,
        } => Some(("calendar sync", Stage::Ingest)),
        Command::Data {
            action: DataCmd::Ingest,
        } => Some(("data ingest", Stage::Ingest)),
        Command::Universe {
            action: UniverseCmd::Verify,
        } => Some(("universe verify", Stage::Ingest)),
        Command::Doctor => Some(("doctor", Stage::Ingest)),
        Command::Capture { .. } => Some(("capture", Stage::Ingest)),
        Command::Run(_) => Some(("run", Stage::Ingest)),
        Command::Ingest {
            action: IngestCmd::Tick,
        } => Some(("ingest tick", Stage::Ingest)),
        Command::Ingest {
            action: IngestCmd::Probe { .. },
        } => Some(("ingest probe", Stage::Ingest)),
        Command::Agent {
            action: AgentCmd::Propose { .. },
        } => Some(("agent propose", Stage::DryRun)),
        Command::Agent {
            action: AgentCmd::Doctor,
        } => Some(("agent doctor", Stage::Ingest)),
        _ => None,
    }
}

/// Check the minimum stage, the keys and the endpoint overrides, then run the
/// command. The checks come before any command module runs, so a refused
/// command loads no config, opens no store and makes no request.
fn dispatch(cli: &Cli) -> anyhow::Result<i32> {
    if let Some((name, required)) = minimum_stage(&cli.command) {
        if let Some(message) = wiring::stage_refusal(name, required)? {
            wiring::log("error", &message);
            return Ok(EXIT_STAGE_FORBIDS);
        }
        // Every command with a minimum stage talks to the network. Keys come
        // first: a missing key is reported before any config problem. Then
        // the endpoint overrides: a refused override is reported before the
        // command module loads the config or opens the store. Each command
        // module loads the config once and builds its own client.
        // `ingest tick` and `ingest probe` talk to the configured sources, so
        // they need an Alpaca key only when an `alpaca` source is configured;
        // `cmd_ingest` checks those keys and the source overrides before any
        // request. `agent propose` and `agent doctor` talk only to the
        // loopback model endpoint, which `ModelClient::new` checks.
        let alpaca_command = !matches!(cli.command, Command::Ingest { .. } | Command::Agent { .. });
        if alpaca_command {
            wiring::load_keys()?;
            wiring::endpoints()?;
        }
    }
    match &cli.command {
        Command::Config { action } => cmd_config::config(action),
        Command::Gates => cmd_config::gates(),
        Command::Calendar { action } => cmd_config::calendar(action),
        Command::Data { action } => cmd_data::data(action),
        Command::Universe { action } => cmd_config::universe(action),
        Command::Doctor => cmd_data::doctor(),
        Command::Capture { out } => cmd_capture::capture(out),
        Command::Backtest { action } => cmd_backtest::backtest(action),
        Command::Validate { action } => cmd_validate::validate(action),
        Command::Run(args) => cmd_run::run(args),
        Command::Halt { action } => cmd_ops::halt(action),
        Command::CancelOpen(args) => cmd_kill::cancel_open(args),
        Command::Flatten(args) => cmd_kill::flatten(args),
        Command::Report => cmd_ops::report(),
        Command::Status { max_age_hours } => cmd_ops::status(*max_age_hours),
        Command::Signoff { action } => cmd_ops::signoff(action),
        Command::Ingest { action } => cmd_ingest::ingest(action),
        Command::Agent { action } => cmd_agent::agent(action),
        Command::Tools { action } => cmd_tools::tools(action),
    }
}

fn main() -> ExitCode {
    let cli = Cli::parse();
    wiring::set_config_flag(cli.config.clone());
    match dispatch(&cli) {
        Ok(code) => ExitCode::from(u8::try_from(code).unwrap_or(1)),
        Err(err) => {
            wiring::log("error", &format!("{err:#}"));
            ExitCode::from(1)
        }
    }
}
