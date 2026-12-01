use std::io;
use std::io::Write;

use anyhow::Result;

use crate::agents_config::AgentsConfig;
use crate::drift;
use crate::git::git;
use crate::paths::Paths;
use crate::scorecard::Scorecard;

pub fn duty(sha: &str, generator_stalls: u32) -> Result<()> {
    let paths = Paths::discover()?;
    let sha = git(&paths.root, ["rev-parse", &format!("{sha}^{{commit}}")])?;
    let config = AgentsConfig::at(&paths, "master")?;
    let card = Scorecard::load(&paths, &sha, &config.resolver)?;
    let drift = drift::current(&paths, &config, &sha)?;
    let (role, reason) = decide(&config, &card, generator_stalls, drift);

    writeln!(io::stdout().lock(), "{role} {reason}")?;

    Ok(())
}

fn decide(
    config: &AgentsConfig,
    card: &Scorecard,
    generator_stalls: u32,
    drift: f64,
) -> (&'static str, String) {
    let duty = &config.duty;
    let reached = card.largest_size().unwrap_or(0);
    if reached < duty.speed_size {
        return ("speed", format!("the suite only reached size {reached}"));
    }
    if let Some(ms) = card.worst_ms(duty.speed_size)
        && ms > duty.max_ms
    {
        return (
            "speed",
            format!(
                "{ms:.0}ms at {} exceeds {:.0}ms",
                duty.speed_size, duty.max_ms
            ),
        );
    }
    let f1 = card.mean_f1(duty.quality_size).unwrap_or(0.0);
    if config.generator_enabled && drift > duty.max_drift && generator_stalls < duty.stall_turns {
        return (
            "generator",
            format!(
                "the resolver's recent gains on synthetic data did not carry over to held-out real data, so the synthetic data is likely missing something real data has; mean F1 at {} is {f1:.4}",
                duty.quality_size
            ),
        );
    }
    if f1 < duty.quality_target {
        return (
            "resolver",
            format!(
                "mean F1 {f1:.4} at {} is below {}",
                duty.quality_size, duty.quality_target
            ),
        );
    }
    if config.generator_enabled && generator_stalls >= duty.stall_turns {
        return (
            "resolver",
            format!(
                "the generator made no progress in {generator_stalls} turns and mean F1 at {} is {f1:.4}",
                duty.quality_size
            ),
        );
    }
    if config.generator_enabled {
        return ("generator", format!("mean F1 {f1:.4} meets the target"));
    }

    (
        "speed",
        format!("mean F1 {f1:.4} meets the target and generator duty is disabled"),
    )
}
