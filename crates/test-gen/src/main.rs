mod args;

use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use anyhow::Result;
use clap::Parser;
use test_gen::GenConfig;
use test_gen::Generator;
use tracing::info;
use util_csv::write_partition;
use util_csv::write_records;

use crate::args::Args;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    let args = Args::parse();

    let path = PathBuf::from("configs/gen").join(format!("{}.toml", args.profile));
    let text = fs::read_to_string(&path).with_context(|| format!("reading {}", path.display()))?;
    let config: GenConfig =
        toml::from_str(&text).with_context(|| format!("parsing {}", path.display()))?;
    config
        .validate()
        .with_context(|| format!("invalid {}", path.display()))?;

    let dataset = Generator::new(config, args.seed).generate(args.size);
    fs::create_dir_all(&args.out)?;
    write_records(&args.out.join("records.csv"), &dataset.records)?;
    write_partition(&args.out.join("truth.csv"), &dataset.truth)?;
    info!(
        profile = args.profile,
        size = args.size,
        seed = args.seed,
        out = %args.out.display(),
        "wrote dataset"
    );

    Ok(())
}
