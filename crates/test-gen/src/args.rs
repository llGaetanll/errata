use std::path::PathBuf;

use clap::Parser;

#[derive(Parser)]
#[command(about = "Writes a generated dataset as records.csv and truth.csv")]
pub struct Args {
    /// Profile name in configs/gen
    #[arg(long)]
    pub profile: String,
    /// Number of records
    #[arg(long)]
    pub size: usize,
    /// Generator seed
    #[arg(long, default_value_t = 42)]
    pub seed: u64,
    /// Output directory
    #[arg(long)]
    pub out: PathBuf,
}
