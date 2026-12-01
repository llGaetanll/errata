use anyhow::Context;
use anyhow::Result;
use serde::Deserialize;

use crate::git::git;
use crate::panel_member::PanelMember;
use crate::paths::Paths;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ValidityConfig {
    pub profile: String,
    pub size: usize,
    pub seed: u64,
    pub real: String,
    pub year_from: String,
    pub year_to: String,
    pub max_mae_rise: f64,
    pub panel: Vec<PanelMember>,
}

impl ValidityConfig {
    pub fn at(paths: &Paths, revision: &str) -> Result<Self> {
        let text = git(&paths.root, ["show", &format!("{revision}:validity.toml")])?;

        toml::from_str(&text).with_context(|| format!("parsing validity.toml at {revision}"))
    }
}
