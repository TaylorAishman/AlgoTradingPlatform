//! `tools list`: the registry IDs with their kinds (Arch 6.10, R-862).

use anyhow::anyhow;
use pt_strategy::registry::{self, UniverseKind};

use crate::cli::ToolsCmd;

/// Run a `tools` subcommand.
pub fn tools(action: &ToolsCmd) -> anyhow::Result<i32> {
    match action {
        ToolsCmd::List => list(),
    }
}

/// Print one `<id> <kind>` line per registry ID, in the order of `IDS`.
/// Reads no config, owner file or store.
fn list() -> anyhow::Result<i32> {
    for id in registry::IDS {
        let kind = match registry::kind(id) {
            Some(UniverseKind::Etf) => "etf",
            Some(UniverseKind::Stock) => "stock",
            None => return Err(anyhow!("registry ID {id} has no kind")),
        };
        println!("{id} {kind}");
    }
    Ok(0)
}
