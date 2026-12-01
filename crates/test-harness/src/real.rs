use std::fs;
use std::fs::File;
use std::path::Path;
use std::process::Command;
use std::time::Instant;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use tracing::info;
use tracing::warn;
use util_csv::read_partition;

use crate::config_rewrite::rewrite;
use crate::fold_counts::fold_counts;
use crate::git::cargo_build;
use crate::git::checkout;
use crate::git::git;
use crate::paths::Paths;
use crate::real_config::RealConfig;
use crate::real_result::RealResult;
use crate::real_results::RealResults;
use crate::split::Split;

pub fn run(sha: &str) -> Result<()> {
    let paths = Paths::discover()?;
    let sha = git(&paths.root, ["rev-parse", &format!("{sha}^{{commit}}")])?;
    fs::create_dir_all(&paths.state)?;
    let lock = File::create(paths.state.join("lock"))?;
    info!("waiting for the harness lock");
    lock.lock()?;

    let worktree = paths.state.join("worktree");
    checkout(&paths.root, &worktree, &sha)?;

    evaluate(&paths, &worktree, &paths.state.join("target"), &sha)
}

pub fn evaluate(paths: &Paths, worktree: &Path, target: &Path, sha: &str) -> Result<()> {
    let config = RealConfig::at(paths, "master")?;
    let (package, binary) = if worktree.join("crates/errata-cli").exists() {
        ("errata-cli", "errata")
    } else {
        ("er-cli", "er")
    };
    cargo_build(worktree, target, package)?;
    let cli = target.join("release").join(binary);
    let scratch = paths.state.join("real-scratch");
    fs::create_dir_all(&scratch)?;

    let mut dev = RealResults {
        sha: sha.to_string(),
        runs: Vec::new(),
    };
    let mut holdout = RealResults {
        sha: sha.to_string(),
        runs: Vec::new(),
    };
    for dataset in &config.datasets {
        let dir = paths.root.join(&dataset.dir);
        if !dir.join("records.csv").exists() {
            warn!(dataset = dataset.name, dir = %dir.display(), "skipping a real dataset that is not on disk");
            continue;
        }
        let Ok(text) = fs::read_to_string(worktree.join(&dataset.config)) else {
            warn!(
                dataset = dataset.name,
                config = dataset.config,
                "skipping a real dataset whose config this commit lacks"
            );
            continue;
        };
        let config_path = scratch.join(format!("{}.toml", dataset.name));
        fs::write(&config_path, rewrite(&text, &dataset.rename)?)?;
        let out = scratch.join(format!("{}.csv", dataset.name));

        let started = Instant::now();
        let output = Command::new(&cli)
            .arg("resolve")
            .arg("--config")
            .arg(&config_path)
            .arg(dir.join("records.csv"))
            .arg("--out")
            .arg(&out)
            .output()
            .context("running the resolver cli")?;
        ensure!(
            output.status.success(),
            "the resolver failed on {}: {}",
            dataset.name,
            String::from_utf8_lossy(&output.stderr).trim()
        );
        let ms = started.elapsed().as_secs_f64() * 1000.0;

        let predicted = read_partition(&out)?;
        let truth = read_partition(&dir.join("truth.csv"))?;
        let (counts, folds) = fold_counts(&predicted, &truth, config.folds)?;
        let result = RealResult {
            dataset: dataset.name.clone(),
            domain: dataset.domain.clone(),
            split: dataset.split,
            records: truth.len(),
            counts,
            folds,
            ms,
        };
        match dataset.split {
            Split::Dev => {
                info!(
                    dataset = dataset.name,
                    f1 = counts.f1(),
                    "measured real dev data"
                );
                dev.runs.push(result);
            }
            Split::Holdout => {
                info!(dataset = dataset.name, "measured held-out real data");
                holdout.runs.push(result);
            }
        }
    }
    dev.save(paths, Split::Dev)?;
    holdout.save(paths, Split::Holdout)?;

    Ok(())
}
