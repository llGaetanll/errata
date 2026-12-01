use anyhow::Context;
use anyhow::Result;
use serde::Deserialize;

use crate::git::git;
use crate::paths::Paths;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct AgentsConfig {
    pub resolver: String,
    pub generator_enabled: bool,
    pub duty: DutyConfig,
    pub judge: JudgeConfig,
    pub realism: RealismConfig,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct DutyConfig {
    pub quality_size: usize,
    pub quality_target: f64,
    pub speed_size: usize,
    pub max_ms: f64,
    pub stall_turns: u32,
    pub max_drift: f64,
    pub drift_window: usize,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JudgeConfig {
    pub f1_tolerance: f64,
    pub slowdown_tolerance: f64,
    pub f1_gain_for_slowdown: f64,
    pub stall_gain: f64,
    pub holdout_min_drop: f64,
    pub holdout_z: f64,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealismConfig {
    pub profile: String,
    pub size: usize,
    pub seed: u64,
    pub reference: String,
    pub tolerance: f64,
    pub pin_margin: f64,
    pub stall_gain: f64,
}

impl AgentsConfig {
    pub fn at(paths: &Paths, revision: &str) -> Result<Self> {
        let text = git(&paths.root, ["show", &format!("{revision}:agents.toml")])?;

        toml::from_str(&text).with_context(|| format!("parsing agents.toml at {revision}"))
    }
}
