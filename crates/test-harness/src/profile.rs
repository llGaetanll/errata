use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use anyhow::Result;
use test_gen::GenConfig;

pub fn load_profile(name: &str) -> Result<GenConfig> {
    let path = PathBuf::from("configs/gen").join(format!("{name}.toml"));
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let config: GenConfig =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    config
        .validate()
        .with_context(|| format!("invalid {}", path.display()))?;

    Ok(config)
}
