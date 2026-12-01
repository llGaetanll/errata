mod args;
mod command;
mod resolve;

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
        Command::Resolve {
            config,
            records,
            out,
        } => resolve::resolve(&config, &records, &out),
    }
}
