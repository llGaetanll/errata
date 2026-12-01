use std::fs;
use std::path::Path;

use anyhow::Result;
use test_gen::Generator;
use tracing::info;
use util_csv::write_partition;
use util_csv::write_records;

use crate::profile::load_profile;

pub fn generate(profile: &str, size: usize, seed: u64, out: &Path) -> Result<()> {
    let config = load_profile(profile)?;
    let dataset = Generator::new(config, seed).generate(size);
    fs::create_dir_all(out)?;
    write_records(&out.join("records.csv"), &dataset.records)?;
    write_partition(&out.join("truth.csv"), &dataset.truth)?;
    info!(profile, size, seed, out = %out.display(), "wrote dataset");

    Ok(())
}
