//! The command tree. Parsing only; no command reads or writes anything here.

use std::path::PathBuf;

use chrono::NaiveDate;
use clap::{Args, Parser, Subcommand};

use crate::cmd_backtest::BacktestCmd;
use crate::cmd_run::RunArgs;

/// Paper trading with an auditable store: backtest, validate, run daily.
#[derive(Debug, Parser)]
#[command(name = "trader", version, about)]
pub struct Cli {
    /// Path to the config file (falls back to PT_CONFIG)
    #[arg(long, global = true, value_name = "PATH")]
    pub config: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Command,
}

#[derive(Debug, Subcommand)]
pub enum Command {
    /// Check the config file
    Config {
        #[command(subcommand)]
        action: ConfigCmd,
    },
    /// Show the stage and the owner checklist
    Gates,
    /// Trading calendar commands
    Calendar {
        #[command(subcommand)]
        action: CalendarCmd,
    },
    /// Market data commands
    Data {
        #[command(subcommand)]
        action: DataCmd,
    },
    /// Universe commands
    Universe {
        #[command(subcommand)]
        action: UniverseCmd,
    },
    /// Smoke-test the account and data plan
    Doctor,
    /// Store the broker's responses, redacted, for test fixtures
    Capture {
        /// Directory the response files and MANIFEST.json are written to
        #[arg(long, value_name = "DIR")]
        out: PathBuf,
    },
    /// Backtest commands
    Backtest {
        #[command(subcommand)]
        action: BacktestCmd,
    },
    /// Overfitting and benchmark statistics
    Validate {
        #[command(subcommand)]
        action: ValidateCmd,
    },
    /// Run every phase that is due; safe to repeat
    Run(RunArgs),
    /// Inspect or change halts
    Halt {
        #[command(subcommand)]
        action: HaltCmd,
    },
    /// Cancel all open orders
    CancelOpen(ConfirmArgs),
    /// Close all positions
    Flatten(ConfirmArgs),
    /// Write the status report
    Report,
    /// Check the heartbeat of the last successful run
    Status {
        /// Fail when the last successful run is older than this
        #[arg(long, value_name = "HOURS")]
        max_age_hours: Option<u64>,
    },
    /// Sign-off report
    Signoff {
        #[command(subcommand)]
        action: SignoffCmd,
    },
    /// Data source ingestion commands
    Ingest {
        #[command(subcommand)]
        action: IngestCmd,
    },
    /// Local-model agent commands
    Agent {
        #[command(subcommand)]
        action: AgentCmd,
    },
    /// Strategy registry commands
    Tools {
        #[command(subcommand)]
        action: ToolsCmd,
    },
}

#[derive(Debug, Args)]
pub struct ConfirmArgs {
    /// Confirm the action
    #[arg(long)]
    pub yes: bool,
}

#[derive(Debug, Subcommand)]
pub enum ConfigCmd {
    /// Validate the config and print its hash
    Check,
}

#[derive(Debug, Subcommand)]
pub enum CalendarCmd {
    /// Import sessions from a CSV file
    Import {
        #[arg(long)]
        csv: PathBuf,
    },
    /// Fetch the calendar from the broker
    Sync,
}

#[derive(Debug, Subcommand)]
pub enum DataCmd {
    /// Import bars from a CSV file
    ImportCsv {
        #[arg(long)]
        csv: PathBuf,
        #[arg(long)]
        adjustment: String,
        #[arg(long)]
        source: String,
    },
    /// Fetch bars from the broker
    Ingest,
    /// Report gaps in the stored bars
    Check,
}

#[derive(Debug, Subcommand)]
pub enum UniverseCmd {
    /// Verify every universe symbol
    Verify,
}

#[derive(Debug, Subcommand)]
pub enum ValidateCmd {
    /// Deflated Sharpe Ratio of a run
    Dsr {
        #[arg(long)]
        run: i64,
    },
    /// Probability of backtest overfitting across runs
    Pbo {
        #[arg(long, value_delimiter = ',')]
        runs: Vec<i64>,
    },
    /// Compare a run with the benchmark run
    Benchmark {
        #[arg(long)]
        run: i64,
        #[arg(long)]
        benchmark_run: i64,
    },
}

#[derive(Debug, Subcommand)]
pub enum HaltCmd {
    /// List active halts
    Status,
    /// Set a manual halt
    Set {
        #[arg(long)]
        reason: String,
    },
    /// Clear a halt
    Clear {
        #[arg(long)]
        id: i64,
        #[arg(long)]
        note: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum SignoffCmd {
    /// Write the sign-off report
    Report,
}

#[derive(Debug, Subcommand)]
pub enum IngestCmd {
    /// Fetch every configured source once and print one line per source
    Tick,
    /// Derive documents and features once and print one line of counts
    Derive,
    /// Print the last successful fetch and the record counts of each source
    Status,
    /// Fetch the first request of one source and print the shape of the response
    Probe {
        /// The configured source to probe
        #[arg(long)]
        source: String,
    },
}

#[derive(Debug, Subcommand)]
pub enum AgentCmd {
    /// Record the proposals of one session and print one line per seed
    Propose {
        /// The session to propose for (YYYY-MM-DD); default: the last
        /// stored session whose cut lies in the past
        #[arg(long, value_name = "DATE")]
        session: Option<NaiveDate>,
    },
    /// Print the agent ID of the configured model, prompt and tools, then
    /// one `key=value` line per component
    Id,
    /// Test the configured model server against the wire format: print `ok`
    /// or the first failed check
    Doctor,
    /// Rebuild every stored bundle of the agent ID and print the counts, then
    /// the hash of each bundle whose stored body differs
    Verify,
    /// Evaluate the stored proposals of the agent ID, write
    /// `agent-report.json` and `agent-report.md` into `run.output_dir` and
    /// print the path of the JSON
    Report,
}

#[derive(Debug, Subcommand)]
pub enum ToolsCmd {
    /// Print every registry ID with its kind, one `<id> <kind>` line each
    List,
}
