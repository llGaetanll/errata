use std::fs;
use std::fs::File;
use std::io;
use std::io::Write;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use tracing::info;
use util_csv::read_partition;
use util_csv::read_records;
use util_csv::write_records;

use crate::agent_view::is_agent;
use crate::config_rewrite::rewrite_with;
use crate::fold_counts::fold_counts;
use crate::git::cargo_build;
use crate::git::checkout;
use crate::git::git;
use crate::member_score::MemberScore;
use crate::paths::Paths;
use crate::real_config::RealConfig;
use crate::real_dataset::RealDataset;
use crate::resolve_cli::resolve_cli;
use crate::split::Split;
use crate::validity_config::ValidityConfig;
use crate::validity_result::ValidityResult;

pub fn show(revision: &str) -> Result<()> {
    ensure!(
        !is_agent(),
        "validity reads held-out results, which agents may not see"
    );
    let paths = Paths::discover()?;
    let result = measure(&paths, revision)?;

    let mut out = io::stdout().lock();
    writeln!(
        out,
        "validity of the generator at {}: mae {:.4}, spearman {:.3}",
        &result.sha[..7],
        result.mae,
        result.spearman
    )?;
    writeln!(
        out,
        "  {:<24} {:>9} {:>9}",
        "panel member", "synthetic", "real"
    )?;
    for member in &result.members {
        writeln!(
            out,
            "  {:<24} {:>9.4} {:>9.4}",
            member.label, member.synthetic, member.real
        )?;
    }

    Ok(())
}

pub fn measure(paths: &Paths, revision: &str) -> Result<ValidityResult> {
    let sha = git(
        &paths.root,
        ["rev-parse", &format!("{revision}^{{commit}}")],
    )?;
    let dir = paths.state.join("holdout").join("validity");
    let out = dir.join(format!("{sha}.json"));
    if let Ok(text) = fs::read_to_string(&out) {
        return Ok(serde_json::from_str(&text)?);
    }
    fs::create_dir_all(&dir)?;
    let lock = File::create(paths.state.join("validity.lock"))?;
    lock.lock()?;

    let config = ValidityConfig::at(paths, "master")?;
    let real = RealConfig::at(paths, "master")?;
    let dataset = real
        .datasets
        .iter()
        .find(|dataset| dataset.name == config.real && dataset.split == Split::Holdout)
        .with_context(|| format!("real.toml has no held-out dataset {}", config.real))?;

    fs::create_dir_all(paths.state.join("validity-scratch"))?;
    let synthetic = generate(paths, &config, &sha)?;
    let mut members = Vec::new();
    for member in &config.panel {
        let cli = cli_at(paths, &member.sha)?;
        let text = git(
            &paths.root,
            [
                "show",
                &format!("{}:configs/resolve/default.toml", member.sha),
            ],
        )?;
        let config_path = paths
            .state
            .join("validity-scratch")
            .join(format!("{}.toml", member.label));
        fs::write(
            &config_path,
            rewrite_with(&text, &member.set, &dataset.rename)?,
        )?;

        let real_f1 = real_f1(paths, dataset, &member.label, &cli, &config_path)?;
        let synthetic_f1 = f1_of(&cli, &config_path, &synthetic, paths)?;
        info!(
            member = member.label,
            synthetic = synthetic_f1,
            "scored a panel member"
        );
        members.push(MemberScore {
            label: member.label.clone(),
            synthetic: synthetic_f1,
            real: real_f1,
        });
    }
    let result = ValidityResult::new(&sha, members);
    fs::write(&out, serde_json::to_string_pretty(&result)?)?;

    Ok(result)
}

fn generate(paths: &Paths, config: &ValidityConfig, sha: &str) -> Result<PathBuf> {
    let generator = paths.state.join("validity-generator");
    let target = paths.state.join("validity-generator-target");
    checkout(&paths.root, &generator, sha)?;
    cargo_build(&generator, &target, "test-gen")?;

    let raw = paths.state.join("validity-data");
    let _ = fs::remove_dir_all(&raw);
    info!(sha, profile = config.profile, "generating for validity");
    let status = Command::new(target.join("release").join("test-gen"))
        .args(["--profile", &config.profile])
        .args(["--size", &config.size.to_string()])
        .args(["--seed", &config.seed.to_string(), "--out"])
        .arg(&raw)
        .current_dir(&generator)
        .status()
        .context("running the generator")?;
    ensure!(status.success(), "generating for validity failed at {sha}");

    let projected = paths.state.join("validity-scratch").join("synthetic");
    fs::create_dir_all(&projected)?;
    let mut records = read_records(&raw.join("records.csv"))?;
    for record in &mut records {
        if let Some(value) = record.fields.remove(&config.year_from)
            && let Some(year) = year_of(&value)
        {
            record.fields.insert(config.year_to.clone(), year);
        }
    }
    write_records(&projected.join("records.csv"), &records)?;
    fs::copy(raw.join("truth.csv"), projected.join("truth.csv"))?;

    Ok(projected)
}

fn year_of(value: &str) -> Option<String> {
    let digits: Vec<char> = value.chars().collect();
    digits.windows(4).find_map(|window| {
        let text: String = window.iter().collect();
        let year: u32 = text.parse().ok()?;
        (1880..=2030).contains(&year).then_some(text)
    })
}

fn cli_at(paths: &Paths, revision: &str) -> Result<PathBuf> {
    let sha = git(
        &paths.root,
        ["rev-parse", &format!("{revision}^{{commit}}")],
    )?;
    let bin = paths.state.join("validity").join("bin").join(&sha);
    if bin.exists() {
        return Ok(bin);
    }
    let worktree = paths.state.join("validity-worktree");
    let target = paths.state.join("validity-target");
    checkout(&paths.root, &worktree, &sha)?;
    let (package, binary) = if worktree.join("crates/errata-cli").exists() {
        ("errata-cli", "errata")
    } else {
        ("er-cli", "er")
    };
    cargo_build(&worktree, &target, package)?;
    fs::create_dir_all(bin.parent().context("no parent")?)?;
    fs::copy(target.join("release").join(binary), &bin)?;

    Ok(bin)
}

fn real_f1(
    paths: &Paths,
    dataset: &RealDataset,
    label: &str,
    cli: &Path,
    config: &Path,
) -> Result<f64> {
    let cache = paths
        .state
        .join("holdout")
        .join("validity")
        .join("real")
        .join(format!("{}-{label}.json", dataset.name));
    if let Ok(text) = fs::read_to_string(&cache) {
        return Ok(serde_json::from_str(&text)?);
    }
    let f1 = f1_of(cli, config, &paths.root.join(&dataset.dir), paths)?;
    fs::create_dir_all(cache.parent().context("no parent")?)?;
    fs::write(&cache, serde_json::to_string(&f1)?)?;

    Ok(f1)
}

fn f1_of(cli: &Path, config: &Path, dir: &Path, paths: &Paths) -> Result<f64> {
    let out = paths.state.join("validity-scratch").join("predicted.csv");
    resolve_cli(cli, config, &dir.join("records.csv"), &out)?;
    let (counts, _) = fold_counts(
        &read_partition(&out)?,
        &read_partition(&dir.join("truth.csv"))?,
        1,
    )?;

    Ok(counts.f1())
}
