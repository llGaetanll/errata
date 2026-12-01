use std::io;
use std::io::Write;

use anyhow::Result;
use anyhow::ensure;

use crate::agent_view::is_agent;
use crate::agents_config::AgentsConfig;
use crate::drift_step::DriftStep;
use crate::git::git;
use crate::paths::Paths;
use crate::real_results::RealResults;
use crate::scorecard::Scorecard;
use crate::split::Split;

const DOMAIN: &str = "people";

pub fn history(
    paths: &Paths,
    start: &str,
    window: usize,
    resolver: &str,
    size: usize,
) -> Result<Vec<DriftStep>> {
    let log = git(
        &paths.root,
        [
            "log",
            "--first-parent",
            "-n",
            &window.to_string(),
            "--format=%H%x1f%h%x1f%s",
            start,
        ],
    )?;
    let mut steps = Vec::new();
    let mut previous: Option<(String, f64, RealResults)> = None;
    let mut drift = 0.0;
    for line in log.lines().rev() {
        let mut parts = line.split('\x1f');
        let (Some(sha), Some(short), Some(subject)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let card = Scorecard::load(paths, sha, resolver).ok();
        let generator = card.as_ref().map(|card| card.results.generator_label());
        let synthetic = card.as_ref().and_then(|card| card.mean_f1(size));
        let dev = RealResults::load(paths, sha, Split::Dev)?.and_then(|real| real.mean_f1(DOMAIN));
        let held_out = RealResults::load(paths, sha, Split::Holdout)?;
        let holdout = held_out.as_ref().and_then(|real| real.mean_f1(DOMAIN));

        if let (Some(generator), Some(synthetic), Some(held_out)) =
            (&generator, synthetic, held_out)
        {
            if let Some((last_generator, last_synthetic, last_held_out)) = &previous
                && last_generator == generator
                && let Some(change) = held_out.mean_change(last_held_out, DOMAIN)
            {
                drift += (synthetic - last_synthetic) - change;
            }
            previous = Some((generator.clone(), synthetic, held_out));
        }
        steps.push(DriftStep {
            short: short.to_string(),
            subject: subject.to_string(),
            generator,
            synthetic,
            dev,
            holdout,
            drift,
        });
    }
    steps.reverse();

    Ok(steps)
}

pub fn current(paths: &Paths, config: &AgentsConfig, sha: &str) -> Result<f64> {
    let steps = history(
        paths,
        sha,
        config.duty.drift_window,
        &config.resolver,
        config.duty.quality_size,
    )?;

    Ok(steps.first().map_or(0.0, |step| step.drift))
}

pub fn show(n: usize) -> Result<()> {
    ensure!(
        !is_agent(),
        "drift reads held-out results, which agents may not see"
    );
    let paths = Paths::discover()?;
    let config = AgentsConfig::at(&paths, "master")?;
    let steps = history(
        &paths,
        "HEAD",
        n,
        &config.resolver,
        config.duty.quality_size,
    )?;
    let cell = |value: Option<f64>| value.map_or_else(|| "-".to_string(), |v| format!("{v:.4}"));

    let mut out = io::stdout().lock();
    writeln!(
        out,
        "{:<8} {:<10} {:>9} {:>9} {:>9} {:>8}  subject",
        "commit", "generator", "synthetic", "people", "people", "drift"
    )?;
    writeln!(
        out,
        "{:<8} {:<10} {:>9} {:>9} {:>9} {:>8}",
        "",
        "",
        format!("f1@{}", config.duty.quality_size / 1000) + "k",
        "dev f1",
        "held f1",
        ""
    )?;
    for step in &steps {
        writeln!(
            out,
            "{:<8} {:<10} {:>9} {:>9} {:>9} {:>+8.4}  {}",
            step.short,
            step.generator.as_deref().unwrap_or("-"),
            cell(step.synthetic),
            cell(step.dev),
            cell(step.holdout),
            step.drift,
            step.subject.chars().take(70).collect::<String>()
        )?;
    }

    Ok(())
}
