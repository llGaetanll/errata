mod agents_config;
mod args;
mod command;
mod dataset;
mod datasets;
mod duty;
mod exact_fields;
mod git;
mod history;
mod judge;
mod memory;
mod one_entity;
mod paths;
mod perf;
mod pin;
mod realism;
mod run;
mod run_result;
mod scorecard;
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
        Command::Duty {
            sha,
            generator_stalls,
        } => duty::duty(&sha, generator_stalls),
        Command::Realism { sha } => realism::show(&sha),
        Command::Pin { sha } => pin::pin(&sha),
        Command::Judge {
            before,
            after,
            role,
        } => judge::judge(&before, &after, &role),
    }
}
