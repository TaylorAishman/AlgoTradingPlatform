//! Records the configured universe of a date (architecture 6.4).

use chrono::NaiveDate;
use pt_config::config::{Config, Instrument};
use pt_core::types::Symbol;
use pt_store::db::Store;
use pt_store::pit::UniverseMember;

use crate::error::DataError;

/// Stores one row per configured instrument for `date` and returns the number of rows
/// stored (R-732). A symbol that `[[stocks]]` names has kind `stock`, every other symbol
/// `etf`. The tradable flag is that of the latest asset snapshot of the symbol; a symbol
/// without one is stored not tradable. A date that is stored already is kept: 0.
pub fn snapshot_universe(store: &Store, cfg: &Config, date: NaiveDate) -> Result<usize, DataError> {
    let rows = cfg
        .universe
        .iter()
        .map(|inst| member(store, cfg, inst))
        .collect::<Result<Vec<_>, _>>()?;
    Ok(store.put_universe_snapshot(date, &rows)?)
}

/// The universe row of one configured instrument.
fn member(store: &Store, cfg: &Config, inst: &Instrument) -> Result<UniverseMember, DataError> {
    let symbol = Symbol::new(&inst.symbol)
        .map_err(|e| DataError::Invalid(format!("{}: {e}", inst.symbol)))?;
    let tradable = store
        .asset_asof(&symbol, None)?
        .is_some_and(|asset| asset.tradable);
    let is_stock = cfg.stocks.iter().any(|stock| stock.symbol == inst.symbol);
    let kind = if is_stock { "stock" } else { "etf" };
    Ok(UniverseMember {
        symbol: inst.symbol.clone(),
        kind: kind.to_string(),
        tradable,
    })
}
