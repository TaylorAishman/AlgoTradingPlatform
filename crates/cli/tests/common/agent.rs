//! A temp home, store and config for the `trader agent` tests, with a loopback fake model.

use std::path::PathBuf;
use std::process::{Command, Output};

use chrono::NaiveDate;
use pt_mock_model::server::MockModel;
use pt_store::db::Store;

const WEIGHTS: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

pub struct AgentEnv {
    pub mock: MockModel,
    pub db: PathBuf,
    dir: tempfile::TempDir,
    home: tempfile::TempDir,
}

/// `model` replaces the `[model]` body when given; `enabled` is the `agent.enabled` flag.
pub fn setup(stage: &str, enabled: bool, model: Option<&str>) -> AgentEnv {
    let mock = MockModel::start();
    let dir = tempfile::tempdir().unwrap();
    let home = tempfile::tempdir().unwrap();
    let db = dir.path().join("t.sqlite");
    let model = model.map_or_else(
        || {
            format!(
                "endpoint = \"{}\"\nname = \"m\"\nweights_sha256 = \"{WEIGHTS}\"\ntraining_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
                mock.url()
            )
        },
        str::to_string,
    );
    let text = format!(
        "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n[agent]\nenabled = {enabled}\ntools = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n\n[model]\n{model}\n[run]\ndb_path = \"{}\"\noutput_dir = \"{}\"\n",
        db.display(),
        dir.path().join("reports").display()
    );
    std::fs::write(dir.path().join("cfg.toml"), text).unwrap();
    std::fs::write(
        home.path().join("owner.toml"),
        format!("stage = \"{stage}\"\nstrategy_allowlist = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n"),
    )
    .unwrap();
    let days = ["2024-02-29", "2024-03-01", "2999-01-04"];
    let sessions: Vec<NaiveDate> = days.iter().map(|d| d.parse().unwrap()).collect();
    Store::open(&db).unwrap().put_sessions(&sessions).unwrap();
    AgentEnv {
        mock,
        db,
        dir,
        home,
    }
}

impl AgentEnv {
    pub fn trader(&self, args: &[&str]) -> Output {
        Command::new(env!("CARGO_BIN_EXE_trader"))
            .arg("--config")
            .arg(self.dir.path().join("cfg.toml"))
            .args(args)
            .current_dir(self.dir.path())
            .env("HOME", self.home.path())
            .env("PT_OWNER_FILE", self.home.path().join("owner.toml"))
            .env_remove("PT_CONFIG")
            .env_remove("PT_SECRETS_FILE")
            .output()
            .unwrap()
    }
}
