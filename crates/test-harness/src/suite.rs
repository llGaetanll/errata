use std::fs;
use std::io;
use std::path::Path;
use std::time::Duration;
use std::time::Instant;

use anyhow::Result;
use api_common::Resolution;
use api_common::Resolver;
use errata_core::Errata;
use test_metrics::Quality;
use tracing::info;

use crate::dataset::Dataset;
use crate::datasets::dataset_dir;
use crate::datasets::ensure_datasets;
use crate::exact_fields::ExactFields;
use crate::memory;
use crate::one_entity::OneEntity;
use crate::paths::Paths;
use crate::perf::Perf;
use crate::run_result::RunResult;
use crate::singletons::Singletons;
use crate::suite_config::SuiteConfig;
use crate::suite_results::SuiteResults;
use crate::table;

pub fn run_suite(sha: &str, out: Option<&Path>) -> Result<()> {
    let suite = SuiteConfig::load(Path::new("suite.toml"))?;
    let paths = Paths::discover()?;
    ensure_datasets(
        &paths,
        &suite.generator,
        &suite.profiles,
        &suite.sizes,
        suite.seed,
    )?;
    let resolvers = resolvers()?;
    let budget = Duration::from_secs(suite.budget_secs);
    let started = Instant::now();
    let mut tiers: Vec<(usize, Duration)> = Vec::new();
    let mut runs = Vec::new();

    for &size in &suite.sizes {
        if let Some(predicted) = predict(&tiers, size)
            && started.elapsed() + predicted > budget
        {
            info!(
                size,
                predicted_secs = predicted.as_secs_f64(),
                "stopping, this size would exceed the budget"
            );
            break;
        }

        let tier_started = Instant::now();
        for profile in &suite.profiles {
            let dataset = Dataset::load(&dataset_dir(
                &paths,
                &suite.generator,
                profile,
                size,
                suite.seed,
            ))?;
            for resolver in &resolvers {
                let run = measure(resolver.as_ref(), profile, size, &dataset)?;
                info!(
                    resolver = run.resolver,
                    profile,
                    size,
                    f1 = run.quality.f1,
                    ms = run.perf.median_ms,
                    "measured"
                );
                runs.push(run);
            }
        }
        tiers.push((size, tier_started.elapsed()));
    }

    let results = SuiteResults {
        sha: sha.to_string(),
        generator: Some(suite.generator.clone()),
        generator_version: None,
        budget_secs: suite.budget_secs,
        elapsed_secs: started.elapsed().as_secs_f64(),
        max_size: tiers.last().map(|(size, _)| *size),
        runs,
    };

    match out {
        Some(path) => {
            let partial = path.with_extension("json.partial");
            fs::write(&partial, serde_json::to_string_pretty(&results)?)?;
            fs::rename(&partial, path)?;
        }
        None => {
            let mut stdout = io::stdout().lock();
            table::write_header(&mut stdout)?;
            for run in &results.runs {
                table::write_row(&mut stdout, run, None)?;
            }
        }
    }

    Ok(())
}

fn resolvers() -> Result<Vec<Box<dyn Resolver>>> {
    let config = fs::read_to_string("configs/resolve/default.toml")?;

    Ok(vec![
        Box::new(Errata::from_toml(&config)?),
        Box::new(Singletons),
        Box::new(OneEntity),
        Box::new(ExactFields::new(
            "exact-name-dob",
            &["first_name", "last_name", "dob"],
        )),
    ])
}

fn predict(tiers: &[(usize, Duration)], size: usize) -> Option<Duration> {
    if tiers.len() < 2 {
        return None;
    }
    let &(last_size, last_time) = tiers.last()?;
    let exponent = match tiers.len().checked_sub(2).map(|index| tiers[index]) {
        Some((previous_size, previous_time)) if previous_time > Duration::ZERO => {
            let time_ratio = last_time.as_secs_f64() / previous_time.as_secs_f64();
            let size_ratio = last_size as f64 / previous_size as f64;
            (time_ratio.ln() / size_ratio.ln()).clamp(1.0, 3.0)
        }
        _ => 1.0,
    };

    Some(last_time.mul_f64((size as f64 / last_size as f64).powf(exponent)))
}

fn measure(
    resolver: &dyn Resolver,
    profile: &str,
    size: usize,
    dataset: &Dataset,
) -> Result<RunResult> {
    let repeats = if size <= 10_000 { 3 } else { 1 };
    let (resolution, first_time, mut peak) = timed(resolver, dataset);
    let mut times = vec![first_time];
    for _ in 1..repeats {
        let (_, time, heap) = timed(resolver, dataset);
        times.push(time);
        peak = peak.max(heap);
    }
    times.sort();
    let median = times[times.len() / 2];

    Ok(RunResult {
        resolver: resolver.name().to_string(),
        profile: profile.to_string(),
        size,
        quality: Quality::measure(&resolution.partition, &dataset.truth)?,
        perf: Perf {
            median_ms: median.as_secs_f64() * 1000.0,
            records_per_sec: size as f64 / median.as_secs_f64().max(1e-9),
            peak_memory_bytes: peak,
            repeats,
            candidate_pairs: resolution.candidate_pairs,
        },
    })
}

fn timed(resolver: &dyn Resolver, dataset: &Dataset) -> (Resolution, Duration, usize) {
    memory::reset_peak();
    let base = memory::resident_bytes("VmRSS:").unwrap_or(0);
    let started = Instant::now();
    let resolution = resolver.resolve(&dataset.records);
    let elapsed = started.elapsed();
    let peak = memory::resident_bytes("VmHWM:").unwrap_or(base);

    (resolution, elapsed, peak.saturating_sub(base))
}
