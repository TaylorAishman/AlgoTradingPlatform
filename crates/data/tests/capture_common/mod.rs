//! Shared setup for the capture tests: a config and a scratch output directory.
#![allow(dead_code)]

use chrono::NaiveDate;
use pt_config::config::{parse, Config};
use std::path::{Path, PathBuf};

const UNIVERSE: &str =
    "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n";

pub fn config() -> Config {
    parse(UNIVERSE).expect("config parses")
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
