use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    /// Build a commit in the harness worktree and record its results
    Run {
        /// Commit to measure
        #[arg(long)]
        sha: Option<String>,
    },
    /// Run the suite on the code in this checkout
    Suite {
        /// Label for the results
        #[arg(long, default_value = "worktree")]
        sha: String,
        /// Write results as JSON here instead of printing a table
        #[arg(long)]
        out: Option<PathBuf>,
    },
    /// Show recorded results for recent commits
    Log {
        /// Number of commits
        #[arg(short, default_value_t = 10)]
        n: usize,
        /// Resolver to show
        #[arg(long, default_value = "exact-name-dob")]
        resolver: String,
        /// Dataset size to show, defaults to the smallest
        #[arg(long)]
        size: Option<usize>,
    },
    /// Write a generated dataset as records.csv and truth.csv
    Generate {
        /// Profile name in configs/gen
        #[arg(long)]
        profile: String,
        /// Number of records
        #[arg(long)]
        size: usize,
        /// Generator seed
        #[arg(long, default_value_t = 42)]
        seed: u64,
        /// Output directory
        #[arg(long)]
        out: PathBuf,
    },
}
