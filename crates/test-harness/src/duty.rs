use std::io;
use std::io::Write;

use anyhow::Result;

use crate::agents_config::AgentsConfig;
use crate::git::git;
use crate::paths::Paths;
use crate::scorecard::Scorecard;

pub fn duty(sha: &str) -> Result<()> {
    let paths = Paths::discover()?;
    let config = AgentsConfig::load(&paths.root.join("agents.toml"))?;
    let sha = git(&paths.root, ["rev-parse", &format!("{sha}^{{commit}}")])?;
    let card = Scorecard::load(&paths, &sha, &config.resolver)?;
    let (role, reason) = decide(&config, &card);

    writeln!(io::stdout().lock(), "{role} {reason}")?;

    Ok(())
}

fn decide(config: &AgentsConfig, card: &Scorecard) -> (&'static str, String) {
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
    if f1 < duty.quality_target {
        return (
            "resolver",
            format!(
                "mean F1 {f1:.4} at {} is below {}",
                duty.quality_size, duty.quality_target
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
