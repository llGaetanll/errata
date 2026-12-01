use std::io;
use std::io::Write;

use anyhow::Result;

use crate::agents_config::AgentsConfig;
use crate::git::git;
use crate::paths::Paths;
use crate::realism::measure;
use crate::scorecard::Scorecard;

pub fn judge(before: &str, after: &str, role: &str) -> Result<()> {
    let paths = Paths::discover()?;
    let config = AgentsConfig::at(&paths, "master")?;
    let resolve = |sha: &str| git(&paths.root, ["rev-parse", &format!("{sha}^{{commit}}")]);
    if role == "generator" {
        let tolerance = config.realism.tolerance;
        let old = measure(&paths, &config.realism, before)?;
        let new = measure(&paths, &config.realism, after)?;
        let verdict = if new < old - tolerance {
            format!("revert realism fell from {old:.4} to {new:.4}")
        } else if new < old + config.realism.stall_gain {
            format!("stall realism {old:.4} -> {new:.4}")
        } else {
            format!("keep realism {old:.4} -> {new:.4}")
        };
        writeln!(io::stdout().lock(), "{verdict}")?;
        return Ok(());
    }
    let verdict = match (
        Scorecard::load(&paths, &resolve(before)?, &config.resolver),
        Scorecard::load(&paths, &resolve(after)?, &config.resolver),
    ) {
        (_, Err(error)) => format!("revert the new commit has no results: {error}"),
        (Err(_), Ok(_)) => "keep there is no baseline to compare with".to_string(),
        (Ok(before), Ok(after)) => compare(&config, &before, &after, role),
    };

    writeln!(io::stdout().lock(), "{verdict}")?;

    Ok(())
}

fn compare(config: &AgentsConfig, before: &Scorecard, after: &Scorecard, role: &str) -> String {
    let judge = &config.judge;
    let size = config.duty.quality_size;
    let (Some(old_f1), Some(new_f1)) = (before.mean_f1(size), after.mean_f1(size)) else {
        return format!("revert the new commit has no F1 at size {size}");
    };
    if new_f1 < old_f1 - judge.f1_tolerance {
        return format!("revert mean F1 at {size} fell from {old_f1:.4} to {new_f1:.4}");
    }

    let shared = before.largest_size().min(after.largest_size());
    if after.largest_size() < before.largest_size() {
        return format!(
            "revert the suite reached size {:?} instead of {:?}",
            after.largest_size(),
            before.largest_size()
        );
    }
    if let Some(size) = shared
        && let (Some(old_ms), Some(new_ms)) = (before.worst_ms(size), after.worst_ms(size))
        && new_ms > old_ms * (1.0 + judge.slowdown_tolerance)
    {
        let gained = new_f1 - old_f1;
        let within_floor = new_ms <= config.duty.max_ms;
        if !(role == "resolver" && gained >= judge.f1_gain_for_slowdown && within_floor) {
            return format!(
                "revert worst time at {size} rose from {old_ms:.0}ms to {new_ms:.0}ms with F1 change {gained:+.4}"
            );
        }
    }

    if new_f1 < old_f1 + judge.stall_gain && role == "resolver" {
        return format!("stall mean F1 at {size} {old_f1:.4} -> {new_f1:.4}");
    }

    format!("keep mean F1 at {size} {old_f1:.4} -> {new_f1:.4}")
}
