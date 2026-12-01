use std::fs;
use std::path::Path;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use serde::Deserialize;

use crate::git::git;
use crate::paths::Paths;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SuiteConfig {
    pub generator: String,
    pub budget_secs: u64,
    pub seed: u64,
    pub sizes: Vec<usize>,
    pub profiles: Vec<String>,
}

impl SuiteConfig {
    pub fn load(path: &Path) -> Result<Self> {
        let text =
            fs::read_to_string(path).with_context(|| format!("reading {}", path.display()))?;

        Self::parse(&text).with_context(|| format!("parsing {}", path.display()))
    }

    pub fn at(paths: &Paths, revision: &str) -> Result<Self> {
        let text = git(&paths.root, ["show", &format!("{revision}:suite.toml")])?;

        Self::parse(&text).with_context(|| format!("parsing suite.toml at {revision}"))
    }

    fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str(text)?;
        ensure!(!config.sizes.is_empty(), "sizes must not be empty");
        ensure!(
            config.sizes.windows(2).all(|pair| pair[0] < pair[1]),
            "sizes must be strictly ascending"
        );
        ensure!(!config.profiles.is_empty(), "profiles must not be empty");

        Ok(config)
    }
}
