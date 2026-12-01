use std::fs;
use std::fs::File;
use std::path::PathBuf;
use std::process::Command;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use tracing::info;

use crate::git::cargo_build;
use crate::git::checkout;
use crate::paths::Paths;

pub fn dataset_dir(
    paths: &Paths,
    generator: &str,
    profile: &str,
    size: usize,
    seed: u64,
) -> PathBuf {
    paths
        .datasets(generator)
        .join(format!("{profile}-{size}-{seed}"))
}

pub fn ensure_datasets(
    paths: &Paths,
    generator: &str,
    profiles: &[String],
    sizes: &[usize],
    seed: u64,
) -> Result<()> {
    let missing: Vec<(&String, usize)> = profiles
        .iter()
        .flat_map(|profile| sizes.iter().map(move |size| (profile, *size)))
        .filter(|(profile, size)| {
            !dataset_dir(paths, generator, profile, *size, seed)
                .join("truth.csv")
                .exists()
        })
        .collect();
    if missing.is_empty() {
        return Ok(());
    }

    fs::create_dir_all(&paths.state)?;
    let lock = File::create(paths.state.join("datasets.lock"))?;
    lock.lock()?;

    let worktree = paths.state.join("generator");
    let target = paths.state.join("generator-target");
    info!(generator, "building the pinned generator");
    checkout(&paths.root, &worktree, &format!("{generator}^{{commit}}"))?;
    cargo_build(&worktree, &target, "test-gen")?;

    for (profile, size) in missing {
        let out = dataset_dir(paths, generator, profile, size, seed);
        if out.join("truth.csv").exists() {
            continue;
        }
        let partial = out.with_extension("partial");
        let _ = fs::remove_dir_all(&partial);
        info!(generator, profile, size, "generating");
        let status = Command::new(target.join("release").join("test-gen"))
            .args(["--profile", profile, "--size", &size.to_string()])
            .args(["--seed", &seed.to_string(), "--out"])
            .arg(&partial)
            .current_dir(&worktree)
            .status()
            .context("running the generator")?;
        ensure!(status.success(), "generating {profile} at {size} failed");
        fs::rename(&partial, &out)?;
    }

    Ok(())
}
