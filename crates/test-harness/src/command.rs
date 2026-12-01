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
        #[arg(long, default_value = "errata")]
        resolver: String,
        /// Dataset size to show, defaults to the smallest
        #[arg(long)]
        size: Option<usize>,
    },
    /// Print which agent is on duty for a commit and why
    Duty {
        /// Commit whose results decide
        #[arg(long, default_value = "master")]
        sha: String,
        /// Generator turns in a row that made no progress
        #[arg(long, default_value_t = 0)]
        generator_stalls: u32,
    },
    /// Print keep, stall or revert for an agent turn that moved master from before to after
    Judge {
        /// Master before the turn
        #[arg(long)]
        before: String,
        /// Master after the turn
        #[arg(long)]
        after: String,
        /// The agent that made the turn
        #[arg(long)]
        role: String,
    },
    /// Score a commit's resolver on the real labeled datasets in real.toml
    Real {
        /// Commit to measure
        #[arg(long, default_value = "HEAD")]
        sha: String,
    },
    /// Show synthetic, real and held-out F1 per commit and the drift between them
    Drift {
        /// Number of commits
        #[arg(short, default_value_t = 20)]
        n: usize,
    },
    /// Score how well the generator at a commit predicts real F1 across a panel of resolvers
    Validity {
        /// Commit whose generator is scored
        #[arg(long, default_value = "master")]
        sha: String,
    },
    /// Print the realism of the generator at a commit, scored on the test reference
    Realism {
        /// Commit whose generator is scored
        #[arg(long, default_value = "master")]
        sha: String,
    },
    /// Print whether the generator at a commit should become the next pinned release
    Pin {
        /// Commit whose generator is the candidate
        #[arg(long, default_value = "master")]
        sha: String,
    },
}
