use std::path::Path;
use std::process::Command;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;

pub fn resolve_cli(cli: &Path, config: &Path, records: &Path, out: &Path) -> Result<()> {
    let output = Command::new(cli)
        .arg("resolve")
        .arg("--config")
        .arg(config)
        .arg(records)
        .arg("--out")
        .arg(out)
        .output()
        .context("running the resolver cli")?;
    ensure!(
        output.status.success(),
        "the resolver failed on {}: {}",
        records.display(),
        String::from_utf8_lossy(&output.stderr).trim()
    );

    Ok(())
}
