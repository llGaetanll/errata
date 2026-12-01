use std::io;
use std::io::Write;

use anyhow::Context;
use anyhow::Result;

use crate::agents_config::AgentsConfig;
use crate::git::git;
use crate::paths::Paths;
use crate::realism::measure;
use crate::suite_config::SuiteConfig;
use crate::validity;
use crate::validity_config::ValidityConfig;

pub fn pin(revision: &str) -> Result<()> {
    let paths = Paths::discover()?;
    let config = AgentsConfig::at(&paths, "master")?;
    let suite = SuiteConfig::at(&paths, revision)?;
    let pinned = measure(&paths, &config.realism, &suite.generator)?;
    let candidate = measure(&paths, &config.realism, revision)?;

    let validity = git(&paths.root, ["cat-file", "-e", "master:validity.toml"]).is_ok();
    let decision = if candidate < pinned + config.realism.pin_margin {
        format!(
            "stay realism {candidate:.4} is not {} above the pinned {} at {pinned:.4}",
            config.realism.pin_margin, suite.generator
        )
    } else if validity
        && let rise = validity_rise(&paths, &suite.generator, revision)?
        && rise > ValidityConfig::at(&paths, "master")?.max_mae_rise
    {
        "stay the candidate predicts real F1 worse than the pinned release does".to_string()
    } else {
        format!(
            "move {} realism {pinned:.4} -> {candidate:.4}",
            next_tag(&paths)?
        )
    };
    writeln!(io::stdout().lock(), "{decision}")?;

    Ok(())
}

fn validity_rise(paths: &Paths, pinned: &str, candidate: &str) -> Result<f64> {
    let old = validity::measure(paths, pinned)?;
    let new = validity::measure(paths, candidate)?;

    Ok(new.mae - old.mae)
}

fn next_tag(paths: &Paths) -> Result<String> {
    let tags = git(&paths.root, ["tag", "--list", "gen-v*"])?;
    let latest = tags
        .lines()
        .filter_map(|tag| tag.strip_prefix("gen-v")?.parse::<u32>().ok())
        .max()
        .context("no gen-v tags exist")?;

    Ok(format!("gen-v{}", latest + 1))
}
