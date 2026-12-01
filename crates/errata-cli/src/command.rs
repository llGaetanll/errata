use std::path::PathBuf;

use clap::Subcommand;

#[derive(Subcommand)]
pub enum Command {
    /// Assign every record to an entity
    Resolve {
        /// Resolver config
        #[arg(long, default_value = "configs/resolve/default.toml")]
        config: PathBuf,
        /// Records CSV with record_id and source columns first
        records: PathBuf,
        /// Output CSV of record_id,entity_id
        #[arg(long)]
        out: PathBuf,
    },
}
