mod args;
mod command;
mod prepare;

use std::fs;
use std::io;
use std::io::Write;
use std::path::Path;

use anyhow::Context;
use anyhow::Result;
use api_common::Partition;
use api_common::Record;
use clap::Parser;
use test_realism::Profile;
use test_realism::Score;
use util_csv::read_partition;
use util_csv::read_records;

use crate::args::Args;
use crate::command::Command;

fn main() -> Result<()> {
    tracing_subscriber::fmt()
        .with_writer(std::io::stderr)
        .init();
    let args = Args::parse();

    match args.command {
        Command::Profile {
            dataset,
            households,
            out,
        } => {
            let (records, truth) = load(&dataset)?;
            let households = households.as_deref().map(load).transpose()?;
            let profile = Profile::compute(
                &records,
                &truth,
                households
                    .as_ref()
                    .map(|(records, truth)| (records.as_slice(), truth)),
            );
            fs::write(&out, serde_json::to_string_pretty(&profile)?)?;
        }
        Command::Score {
            reference,
            dataset,
            out,
            top,
        } => {
            let text = fs::read_to_string(&reference)
                .with_context(|| format!("reading {}", reference.display()))?;
            let reference: Profile = serde_json::from_str(&text)?;
            let (records, truth) = load(&dataset)?;
            let score = Score::compare(&reference, &Profile::compute(&records, &truth, None));
            match out {
                Some(path) => fs::write(path, serde_json::to_string_pretty(&score)?)?,
                None => print(&score, top)?,
            }
        }
        Command::Compare {
            reference,
            candidate,
        } => {
            let reference: Profile = serde_json::from_str(&fs::read_to_string(&reference)?)?;
            let candidate: Profile = serde_json::from_str(&fs::read_to_string(&candidate)?)?;
            print(&Score::compare(&reference, &candidate), 15)?;
        }
        Command::PrepareNc {
            current,
            snapshot,
            snapshot_year,
            out,
        } => prepare::prepare(&current, &snapshot, snapshot_year, &out)?,
    }

    Ok(())
}

fn print(score: &Score, top: usize) -> Result<()> {
    let mut stdout = io::stdout().lock();
    writeln!(stdout, "realism {:.4}", score.realism)?;
    for (name, distance) in score.distances.iter().take(top) {
        writeln!(stdout, "  {distance:.3}  {name}")?;
    }

    Ok(())
}

fn load(dir: &Path) -> Result<(Vec<Record>, Partition)> {
    Ok((
        read_records(&dir.join("records.csv"))?,
        read_partition(&dir.join("truth.csv"))?,
    ))
}
