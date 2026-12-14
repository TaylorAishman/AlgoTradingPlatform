//! Shared fixtures of the `propose` tests: the agent config of the requirements, the model mock,
//! an in-memory store, a fixed clock and a view loader of an empty `MemoryView`.

use std::time::Duration;

use chrono::{DateTime, NaiveDate, Utc};
use pt_agent::agent_id::{agent_id, AgentSpec};
use pt_agent::bundle::{sha256_hex, BUNDLE_VERSION};
use pt_agent::error::AgentError;
use pt_agent::prompt::SYSTEM_PROMPT;
use pt_agent::run::{propose, ProposeReport, ViewLoader};
use pt_config::config::{parse, Config};
use pt_core::clock::FixedClock;
use pt_core::view::{HistoryView, MemoryView};
use pt_mock_model::server::MockModel;
use pt_model::client::ModelClient;
use pt_store::db::Store;

pub const WEIGHTS: &str = "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa";

pub fn at(text: &str) -> DateTime<Utc> {
    DateTime::parse_from_rfc3339(text)
        .expect("an instant")
        .with_timezone(&Utc)
}

pub fn session() -> NaiveDate {
    NaiveDate::from_ymd_opt(2024, 3, 1).expect("a date")
}

pub fn allowlist() -> Vec<String> {
    vec!["tsmom-v1".to_string(), "bh-volscaled-v1".to_string()]
}

/// A view loader that answers an empty view.
pub fn empty_view(_created_at: DateTime<Utc>) -> Result<Box<dyn HistoryView>, AgentError> {
    Ok(Box::new(MemoryView::new()))
}

/// The agent config of the requirements, the model mock and the stores around one `propose`.
pub struct Setup {
    pub mock: MockModel,
    pub store: Store,
    pub cfg: Config,
    pub client: ModelClient,
    pub clock: FixedClock,
}

impl Setup {
    pub fn new() -> Setup {
        let mock = MockModel::start();
        let text = format!(
            "[[universe]]\nsymbol = \"SPY\"\nasset_class = \"equity\"\nshortable = true\n\n\
[[universe]]\nsymbol = \"TLT\"\nasset_class = \"treasury\"\nshortable = false\n\n\
[agent]\nenabled = true\ntools = [\"tsmom-v1\", \"bh-volscaled-v1\"]\n\n\
[model]\nendpoint = \"{}\"\nname = \"m\"\nweights_sha256 = \"{WEIGHTS}\"\n\
training_cutoff = \"2024-01-31\"\ntemperature = 0.7\nseeds = [1, 2]\nmax_tokens = 512\n",
            mock.url()
        );
        let cfg = parse(&text).expect("the agent config parses");
        let client = ModelClient::new(&cfg.model.endpoint, &cfg.model.path, Duration::from_secs(5))
            .expect("a loopback client");
        Setup {
            mock,
            store: Store::open_in_memory().expect("a store"),
            cfg,
            client,
            clock: FixedClock(at("2024-03-01T22:30:00.789Z")),
        }
    }

    /// The agent ID of this config (Arch 6.6 "Agent ID, exact").
    pub fn agent_id(&self) -> String {
        let seeds: Vec<i64> = self
            .cfg
            .model
            .seeds
            .iter()
            .map(|s| i64::try_from(*s).expect("a seed"))
            .collect();
        agent_id(&AgentSpec {
            model_name: &self.cfg.model.name,
            weights_sha256: &self.cfg.model.weights_sha256,
            prompt_sha256: &sha256_hex(SYSTEM_PROMPT),
            bundle_version: BUNDLE_VERSION,
            tools: &self.cfg.agent.tools,
            temperature: self.cfg.model.temperature,
            seeds: &seeds,
            max_tokens: self.cfg.model.max_tokens,
            max_tool_calls: self.cfg.agent.max_tool_calls,
        })
    }

    pub fn propose(&self, views: &ViewLoader) -> Result<ProposeReport, AgentError> {
        propose(
            &self.store,
            &self.cfg,
            &self.client,
            views,
            &allowlist(),
            session(),
            &self.clock,
        )
    }
}
