use std::fs;
use std::fs::File;
use std::process::Command;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use tracing::info;

use crate::git::cargo_build;
use crate::git::checkout;
use crate::git::git;
use crate::paths::Paths;
use crate::real;

pub fn run(sha: Option<&str>) -> Result<()> {
    let paths = Paths::discover()?;
    let sha = git(
        &paths.root,
        [
            "rev-parse",
            &format!("{}^{{commit}}", sha.unwrap_or("HEAD")),
        ],
    )?;
    fs::create_dir_all(&paths.state)?;
    fs::create_dir_all(&paths.results)?;

    let lock = File::create(paths.state.join("lock"))?;
    info!("waiting for the harness lock");
    lock.lock()?;

    let worktree = paths.state.join("worktree");
    let target = paths.state.join("target");
    checkout(&paths.root, &worktree, &sha)?;
    info!(sha, "building");
    cargo_build(&worktree, &target, "test-harness")?;

    let out = paths.results.join(format!("{sha}.json"));
    info!(sha, "running the suite");
    let status = Command::new(target.join("release").join("test-harness"))
        .args(["suite", "--sha", &sha, "--out"])
        .arg(&out)
        .current_dir(&worktree)
        .status()
        .context("running the suite")?;
    ensure!(status.success(), "the suite failed on {sha}");
    info!(sha, path = %out.display(), "recorded results");

    if git(&paths.root, ["cat-file", "-e", "master:real.toml"]).is_ok() {
        real::evaluate(&paths, &worktree, &target, &sha)?;
    }

    Ok(())
}
