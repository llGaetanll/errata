mod args;
mod command;
mod exact_fields;
mod generate;
mod git;
mod history;
mod memory;
mod one_entity;
mod perf;
mod profile;
mod run;
mod run_result;
mod singletons;
mod suite;
mod suite_config;
mod suite_results;
mod table;

use anyhow::Result;
use clap::Parser;

use crate::args::Args;
use crate::command::Command;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    let args = Args::parse();

    match args.command {
        Command::Run { sha } => run::run(sha.as_deref()),
        Command::Suite { sha, out } => suite::run_suite(&sha, out.as_deref()),
        Command::Log { n, resolver, size } => history::show(n, &resolver, size),
        Command::Generate {
            profile,
            size,
            seed,
            out,
        } => generate::generate(&profile, size, seed, &out),
    }
}
