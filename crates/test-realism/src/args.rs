use clap::Parser;

use crate::command::Command;

#[derive(Parser)]
#[command(about = "Measures how realistic a dataset is against real records")]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}
