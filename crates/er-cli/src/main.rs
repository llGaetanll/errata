mod args;

use clap::Parser;

use crate::args::Args;

fn main() {
    Args::parse();
}
