use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::process::Command;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use serde::Deserialize;
use tracing::info;

use crate::agents_config::AgentsConfig;
use crate::agents_config::RealismConfig;
use crate::git::cargo_build;
use crate::git::checkout;
use crate::git::git;
use crate::paths::Paths;

#[derive(Deserialize)]
struct Score {
    realism: f64,
}

pub fn show(revision: &str) -> Result<()> {
    let paths = Paths::discover()?;
    let config = AgentsConfig::load(&paths.root.join("agents.toml"))?;
    let realism = measure(&paths, &config.realism, revision)?;

    writeln!(io::stdout().lock(), "{realism:.4}")?;

    Ok(())
}

pub fn measure(paths: &Paths, config: &RealismConfig, revision: &str) -> Result<f64> {
    let sha = git(
        &paths.root,
        ["rev-parse", &format!("{revision}^{{commit}}")],
    )?;
    let dir = paths.results.join("realism");
    let out = dir.join(format!("{sha}.json"));
    if !out.exists() {
        fs::create_dir_all(&dir)?;
        fs::create_dir_all(&paths.state)?;
        let lock = File::create(paths.state.join("realism.lock"))?;
        lock.lock()?;
        if !out.exists() {
            score(paths, config, &sha, &out)?;
        }
    }
    let score: Score = serde_json::from_str(&fs::read_to_string(&out)?)?;

    Ok(score.realism)
}

fn score(paths: &Paths, config: &RealismConfig, sha: &str, out: &std::path::Path) -> Result<()> {
    let reference = paths.root.join(&config.reference);
    ensure!(
        reference.exists(),
        "no realism reference at {}, run scripts/realism/prepare.sh",
        reference.display()
    );

    let tool = paths.state.join("realism-tool");
    let tool_target = paths.state.join("realism-tool-target");
    checkout(&paths.root, &tool, "master")?;
    cargo_build(&tool, &tool_target, "test-realism")?;

    let generator = paths.state.join("realism-generator");
    let generator_target = paths.state.join("realism-generator-target");
    checkout(&paths.root, &generator, sha)?;
    cargo_build(&generator, &generator_target, "test-gen")?;

    let data = paths.state.join("realism-data");
    let _ = fs::remove_dir_all(&data);
    info!(
        sha,
        profile = config.profile,
        size = config.size,
        "generating for realism"
    );
    let status = Command::new(generator_target.join("release").join("test-gen"))
        .args([
            "--profile",
            &config.profile,
            "--size",
            &config.size.to_string(),
        ])
        .args(["--seed", &config.seed.to_string(), "--out"])
        .arg(&data)
        .current_dir(&generator)
        .status()
        .context("running the generator")?;
    ensure!(status.success(), "generating for realism failed at {sha}");

    let partial = out.with_extension("partial");
    let status = Command::new(tool_target.join("release").join("test-realism"))
        .args(["score", "--reference"])
        .arg(&reference)
        .arg("--dataset")
        .arg(&data)
        .arg("--out")
        .arg(&partial)
        .status()
        .context("running test-realism")?;
    ensure!(status.success(), "scoring realism failed at {sha}");
    fs::rename(&partial, out)?;
    let _ = fs::remove_dir_all(&data);

    Ok(())
}
