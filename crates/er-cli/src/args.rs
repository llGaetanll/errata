use clap::Parser;

use crate::command::Command;

#[derive(Parser)]
#[command(version, about = "Entity resolution")]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}
