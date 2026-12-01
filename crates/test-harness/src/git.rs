use std::ffi::OsStr;
use std::path::Path;
use std::process::Command;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;

const HOOK_VARIABLES: [&str; 4] = ["GIT_DIR", "GIT_INDEX_FILE", "GIT_WORK_TREE", "GIT_PREFIX"];

pub fn git<I, S>(dir: &Path, args: I) -> Result<String>
where
    I: IntoIterator<Item = S>,
    S: AsRef<OsStr>,
{
    let args: Vec<_> = args
        .into_iter()
        .map(|arg| arg.as_ref().to_os_string())
        .collect();
    let mut command = Command::new("git");
    command.current_dir(dir).args(&args);
    for variable in HOOK_VARIABLES {
        command.env_remove(variable);
    }
    let output = command
        .output()
        .with_context(|| format!("running git {args:?}"))?;
    ensure!(
        output.status.success(),
        "git {args:?} failed: {}",
        String::from_utf8_lossy(&output.stderr).trim()
    );

    Ok(String::from_utf8(output.stdout)?.trim().to_string())
}

pub fn checkout(root: &Path, worktree: &Path, revision: &str) -> Result<()> {
    git(root, ["worktree", "prune"])?;
    if worktree.exists() {
        git(
            worktree,
            ["checkout", "--quiet", "--detach", "--force", revision],
        )?;
        git(worktree, ["clean", "-fdxq"])?;
    } else {
        git(
            root,
            [
                OsStr::new("worktree"),
                OsStr::new("add"),
                OsStr::new("--quiet"),
                OsStr::new("--detach"),
                worktree.as_os_str(),
                OsStr::new(revision),
            ],
        )?;
    }

    Ok(())
}

pub fn cargo_build(dir: &Path, target: &Path, package: &str) -> Result<()> {
    let status = Command::new("cargo")
        .args(["build", "--release", "--quiet", "-p", package])
        .current_dir(dir)
        .env("CARGO_TARGET_DIR", target)
        .status()
        .context("running cargo")?;
    ensure!(
        status.success(),
        "building {package} in {} failed",
        dir.display()
    );

    Ok(())
}
