use std::io;
use std::io::Write;

use anyhow::Context;
use anyhow::Result;

use crate::agents_config::AgentsConfig;
use crate::paths::Paths;
use crate::realism::measure;
use crate::suite_config::SuiteConfig;

pub fn pin(revision: &str) -> Result<()> {
    let paths = Paths::discover()?;
    let config = AgentsConfig::load(&paths.root.join("agents.toml"))?;
    let suite = SuiteConfig::load(&paths.root.join("suite.toml"))?;
    let pinned = measure(&paths, &config.realism, &suite.generator)?;
    let candidate = measure(&paths, &config.realism, revision)?;

    let decision = if candidate >= pinned + config.realism.pin_margin {
        format!(
            "move {} realism {pinned:.4} -> {candidate:.4}",
            next_tag(&paths)?
        )
    } else {
        format!(
            "stay realism {candidate:.4} is not {} above the pinned {} at {pinned:.4}",
            config.realism.pin_margin, suite.generator
        )
    };
    writeln!(io::stdout().lock(), "{decision}")?;

    Ok(())
}

fn next_tag(paths: &Paths) -> Result<String> {
    let tags = crate::git::git(&paths.root, ["tag", "--list", "gen-v*"])?;
    let latest = tags
        .lines()
        .filter_map(|tag| tag.strip_prefix("gen-v")?.parse::<u32>().ok())
        .max()
        .context("no gen-v tags exist")?;

    Ok(format!("gen-v{}", latest + 1))
}
