use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    /// Compute a dataset's profile and write it as JSON
    Profile {
        /// Directory with records.csv and truth.csv
        #[arg(long)]
        dataset: PathBuf,
        /// Directory with a whole population for address statistics
        #[arg(long)]
        households: Option<PathBuf>,
        /// Output JSON
        #[arg(long)]
        out: PathBuf,
    },
    /// Score a dataset against a reference profile
    Score {
        /// Reference profile JSON
        #[arg(long)]
        reference: PathBuf,
        /// Directory with records.csv and truth.csv
        #[arg(long)]
        dataset: PathBuf,
        /// Write the score as JSON here instead of printing a summary
        #[arg(long)]
        out: Option<PathBuf>,
        /// Number of least realistic statistics to print
        #[arg(long, default_value_t = 15)]
        top: usize,
    },
    /// Score one profile against another
    Compare {
        /// Reference profile JSON
        #[arg(long)]
        reference: PathBuf,
        /// Candidate profile JSON
        #[arg(long)]
        candidate: PathBuf,
    },
    /// Turn North Carolina voter files into dev and test reference datasets
    PrepareNc {
        /// Current statewide file as UTF-8 tab separated text
        #[arg(long)]
        current: PathBuf,
        /// Older snapshot file as UTF-8 tab separated text
        #[arg(long)]
        snapshot: PathBuf,
        /// Year the snapshot was taken, to turn ages into birth years
        #[arg(long)]
        snapshot_year: u32,
        /// Output directory
        #[arg(long)]
        out: PathBuf,
    },
}
