//! `capture`: store the broker's responses, redacted, under one directory.

use std::path::Path;

use crate::wiring;

/// Bars entries start with this file-name prefix; their status never changes
/// the exit code (Arch 6.2).
const BARS_PREFIX: &str = "bars_";

/// Run the capture into `out`, print one `<file> <status> <records or ->` line
/// per entry, and exit 0 when every trading-host request answered 200, else 1.
pub fn capture(out: &Path) -> anyhow::Result<i32> {
    let cfg = wiring::load_config()?;
    let keys = wiring::load_keys()?;
    let scrub = vec![
        keys.key_id.expose().to_string(),
        keys.secret_key.expose().to_string(),
    ];
    let http = wiring::build_client(cfg.data.max_requests_per_minute)?;
    let today = chrono::Utc::now().date_naive();
    let entries = pt_data::capture::capture(&http, &cfg, out, &scrub, today)?;
    let mut failed = false;
    for entry in &entries {
        let records = match entry.records {
            Some(n) => n.to_string(),
            None => "-".to_string(),
        };
        println!("{} {} {}", entry.file, entry.status, records);
        if !entry.file.starts_with(BARS_PREFIX) && entry.status != 200 {
            failed = true;
        }
    }
    Ok(i32::from(failed))
}
