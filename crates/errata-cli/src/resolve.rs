use std::collections::HashSet;
use std::fs;
use std::path::Path;
use std::time::Instant;

use anyhow::Context;
use anyhow::Result;
use api_common::Resolver;
use errata_core::Errata;
use tracing::info;
use util_csv::read_records;
use util_csv::write_partition;

pub fn resolve(config: &Path, records: &Path, out: &Path) -> Result<()> {
    let text =
        fs::read_to_string(config).with_context(|| format!("reading {}", config.display()))?;
    let errata = Errata::from_toml(&text)?;
    let records = read_records(records)?;

    let started = Instant::now();
    let resolution = errata.resolve(&records);
    let entities = resolution
        .partition
        .iter()
        .map(|(_, entity)| entity)
        .collect::<HashSet<_>>()
        .len();
    info!(
        records = records.len(),
        entities,
        candidate_pairs = resolution.candidate_pairs,
        ms = started.elapsed().as_secs_f64() * 1000.0,
        "resolved"
    );
    write_partition(out, &resolution.partition)?;

    Ok(())
}
