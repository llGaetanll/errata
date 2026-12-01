mod agent_view;
mod agents_config;
mod args;
mod command;
mod config_rewrite;
mod dataset;
mod datasets;
mod drift;
mod drift_step;
mod duty;
mod exact_fields;
mod fold_counts;
mod git;
mod history;
mod judge;
mod member_score;
mod memory;
mod one_entity;
mod pair_counts;
mod panel_member;
mod paths;
mod perf;
mod pin;
mod real;
mod real_config;
mod real_dataset;
mod real_result;
mod real_results;
mod realism;
mod rename;
mod resolve_cli;
mod run;
mod run_result;
mod scorecard;
mod singletons;
mod split;
mod suite;
mod suite_config;
mod suite_results;
mod table;
mod validity;
mod validity_config;
mod validity_result;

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
        Command::Real { sha } => real::run(&sha),
        Command::Drift { n } => drift::show(n),
        Command::Validity { sha } => validity::show(&sha),
        Command::Pin { sha } => pin::pin(&sha),
        Command::Judge {
            before,
            after,
            role,
        } => judge::judge(&before, &after, &role),
    }
}
