use std::ffi::OsStr;
use std::fs;
use std::fs::File;
use std::process::Command;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use tracing::info;

use crate::git::git;
use crate::git::repo_root;

pub fn run(sha: Option<&str>) -> Result<()> {
    let root = repo_root()?;
    let sha = git(
        &root,
        [
            "rev-parse",
            &format!("{}^{{commit}}", sha.unwrap_or("HEAD")),
        ],
    )?;
    let harness = root.join(".harness");
    fs::create_dir_all(&harness)?;

    let lock = File::create(harness.join("lock"))?;
    info!("waiting for the harness lock");
    lock.lock()?;

    let worktree = harness.join("worktree");
    git(&root, ["worktree", "prune"])?;
    if worktree.exists() {
        git(
            &worktree,
            ["checkout", "--quiet", "--detach", "--force", &sha],
        )?;
        git(&worktree, ["clean", "-fdxq"])?;
    } else {
        git(
            &root,
            [
                OsStr::new("worktree"),
                OsStr::new("add"),
                OsStr::new("--quiet"),
                OsStr::new("--detach"),
                worktree.as_os_str(),
                OsStr::new(&sha),
            ],
        )?;
    }

    info!(sha, "building");
    let target = harness.join("target");
    let status = Command::new("cargo")
        .args(["build", "--release", "--quiet", "-p", "test-harness"])
        .current_dir(&worktree)
        .env("CARGO_TARGET_DIR", &target)
        .status()
        .context("running cargo")?;
    ensure!(status.success(), "building {sha} failed");

    let results = root.join("results");
    fs::create_dir_all(&results)?;
    let out = results.join(format!("{sha}.json"));
    info!(sha, "running the suite");
    let status = Command::new(target.join("release").join("test-harness"))
        .args(["suite", "--sha", &sha, "--out"])
        .arg(&out)
        .current_dir(&worktree)
        .status()
        .context("running the suite")?;
    ensure!(status.success(), "the suite failed on {sha}");
    info!(sha, path = %out.display(), "recorded results");

    Ok(())
}
