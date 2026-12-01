use clap::Parser;

use crate::command::Command;

#[derive(Parser)]
#[command(about = "Measures entity resolvers on generated data, per commit")]
pub struct Args {
    #[command(subcommand)]
    pub command: Command,
}
