use anyhow::Context;
use anyhow::Result;
use serde::Deserialize;

use crate::git::git;
use crate::paths::Paths;
use crate::real_dataset::RealDataset;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealConfig {
    pub folds: u64,
    pub datasets: Vec<RealDataset>,
}

impl RealConfig {
    pub fn at(paths: &Paths, revision: &str) -> Result<Self> {
        let text = git(&paths.root, ["show", &format!("{revision}:real.toml")])?;

        toml::from_str(&text).with_context(|| format!("parsing real.toml at {revision}"))
    }
}
