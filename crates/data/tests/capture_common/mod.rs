//! Shared setup for the capture tests: a config and a scratch output directory.
#![allow(dead_code)]

use chrono::NaiveDate;
use pt_config::config::{parse, Config};
use pt_mock_alpaca::server::MockAlpaca;
use std::path::{Path, PathBuf};

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

pub fn config() -> Config {
    parse(UNIVERSE).expect("config parses")
}

/// A config whose first universe symbol is `symbol`.
pub fn config_with_symbol(symbol: &str) -> Config {
    parse(&format!(
        "[[universe]]\nsymbol = \"{symbol}\"\nasset_class = \"equity\"\nshortable = true\n"
    ))
    .expect("config parses")
}

/// Bars of `symbol` seeded for feed `sip` with adjustment `raw`: three dated
/// 2024-02-16 to 2024-02-29 and two outside that range.
pub const SIP_RAW_DATES: [&str; 5] = [
    "2024-02-15",
    "2024-02-16",
    "2024-02-20",
    "2024-02-29",
    "2024-03-01",
];

/// Bars of `symbol` seeded for feed `sip` with adjustment `all`: two dated
/// 2024-02-16 to 2024-02-29 and one outside that range.
pub const SIP_ALL_DATES: [&str; 3] = ["2024-02-14", "2024-02-21", "2024-02-28"];

/// The capture mock of requirements.md: an account, a clock, five sessions
/// (three dated 2024-01-31 to 2024-03-01), the asset `symbol`, one order that
/// is filled, which leaves one order, one position and one FILL activity, the
/// raw and `all` sip bars of `symbol` above, and the feed `iex` denied.
pub fn capture_mock(symbol: &str) -> MockAlpaca {
    build_capture_mock(symbol, true)
}

/// The capture mock without `seed_asset`: the asset request of `symbol` is a 404.
pub fn capture_mock_without_asset(symbol: &str) -> MockAlpaca {
    build_capture_mock(symbol, false)
}

fn build_capture_mock(symbol: &str, with_asset: bool) -> MockAlpaca {
    let mock = MockAlpaca::start();
    mock.seed_account("100000");
    mock.set_clock(
        "2024-03-01T15:00:00Z",
        true,
        "2024-03-04T14:30:00Z",
        "2024-03-01T21:00:00Z",
    );
    mock.seed_sessions(&[
        "2024-01-30",
        "2024-01-31",
        "2024-02-15",
        "2024-03-01",
        "2024-03-04",
    ]);
    if with_asset {
        mock.seed_asset(symbol, true, true, true);
    }
    mock.seed_foreign_order("capture-order", symbol, "buy", 10);
    mock.fill("capture-order", 10, "100.5");
    mock.seed_bars("raw", "sip", bars_of(symbol, &SIP_RAW_DATES));
    mock.seed_bars("all", "sip", bars_of(symbol, &SIP_ALL_DATES));
    mock.deny_feed("iex");
    mock
}

/// One daily bar of `symbol` per date, with fixed prices and volume.
fn bars_of(symbol: &str, dates: &[&str]) -> Vec<(String, String, f64, f64, f64, f64, u64)> {
    dates
        .iter()
        .map(|date| {
            (
                symbol.to_string(),
                date.to_string(),
                1.0,
                2.0,
                0.5,
                1.5,
                100,
            )
        })
        .collect()
}

pub fn today() -> NaiveDate {
    "2024-03-01".parse().expect("date")
}

/// An existing, empty scratch directory under the system temp directory,
/// removed when dropped.
pub struct Scratch {
    dir: PathBuf,
}

impl Scratch {
    pub fn new(name: &str) -> Scratch {
        let dir = std::env::temp_dir().join(format!("pt-capture-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create scratch dir");
        Scratch { dir }
    }

    pub fn path(&self) -> &Path {
        &self.dir
    }

    pub fn read(&self, file: &str) -> String {
        std::fs::read_to_string(self.dir.join(file)).expect("read captured file")
    }

    /// The text of every regular file in the directory.
    pub fn all_texts(&self) -> Vec<(String, String)> {
        std::fs::read_dir(&self.dir)
            .expect("read dir")
            .map(|e| {
                let e = e.expect("entry");
                let text = std::fs::read_to_string(e.path()).expect("read file");
                (e.file_name().to_string_lossy().into_owned(), text)
            })
            .collect()
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}
