use std::fs;
use std::path::Path;

use anyhow::Context;
use anyhow::Result;
use serde::Deserialize;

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
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct JudgeConfig {
    pub f1_tolerance: f64,
    pub slowdown_tolerance: f64,
    pub f1_gain_for_slowdown: f64,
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
}

impl AgentsConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;

        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))
    }
}
