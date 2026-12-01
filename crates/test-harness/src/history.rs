use std::collections::HashMap;
use std::fs;
use std::io;
use std::io::Write;

use anyhow::Context;
use anyhow::Result;

use crate::agent_view::is_agent;
use crate::git::git;
use crate::paths::Paths;
use crate::real_results::RealResults;
use crate::split::Split;
use crate::suite_results::SuiteResults;
use crate::table;

struct Entry {
    sha: String,
    short: String,
    subject: String,
    log_exists: bool,
    results: Option<SuiteResults>,
}

pub fn show(n: usize, resolver: &str, size: Option<usize>) -> Result<()> {
    let paths = Paths::discover()?;
    let root = paths.root.clone();
    let log = git(
        &root,
        ["log", "-n", &n.to_string(), "--format=%H%x1f%h%x1f%s"],
    )?;

    let mut entries = Vec::new();
    for line in log.lines() {
        let mut parts = line.split('\x1f');
        let (Some(sha), Some(short), Some(subject)) = (parts.next(), parts.next(), parts.next())
        else {
            continue;
        };
        let path = paths.results.join(format!("{sha}.json"));
        let results = if path.exists() {
            let text = fs::read_to_string(&path)?;
            Some(
                serde_json::from_str(&text)
                    .with_context(|| format!("parsing {}", path.display()))?,
            )
        } else {
            None
        };
        entries.push(Entry {
            sha: sha.to_string(),
            short: short.to_string(),
            subject: subject.to_string(),
            log_exists: paths.results.join(format!("{sha}.log")).exists(),
            results,
        });
    }

    let size = size.or_else(|| {
        entries
            .iter()
            .filter_map(|entry| entry.results.as_ref())
            .flat_map(|results| results.runs.iter().map(|run| run.size))
            .min()
    });

    let mut deltas: Vec<HashMap<String, f64>> = vec![HashMap::new(); entries.len()];
    let mut previous: HashMap<String, (String, f64)> = HashMap::new();
    for (index, entry) in entries.iter().enumerate().rev() {
        let Some(results) = &entry.results else {
            continue;
        };
        for run in &results.runs {
            if run.resolver != resolver || Some(run.size) != size {
                continue;
            }
            if let Some((version, f1)) = previous.get(&run.profile)
                && *version == results.generator_label()
            {
                deltas[index].insert(run.profile.clone(), run.quality.f1 - f1);
            }
            previous.insert(
                run.profile.clone(),
                (results.generator_label(), run.quality.f1),
            );
        }
    }

    let mut out = io::stdout().lock();
    table::write_header(&mut out)?;
    for (entry, deltas) in entries.iter().zip(&deltas) {
        match &entry.results {
            Some(results) => {
                writeln!(
                    out,
                    "{} {}  (generator {}, max size {}, {:.1}s)",
                    entry.short,
                    entry.subject,
                    results.generator_label(),
                    results
                        .max_size
                        .map_or_else(|| "-".to_string(), |size| size.to_string()),
                    results.elapsed_secs
                )?;
                for run in &results.runs {
                    if run.resolver == resolver && Some(run.size) == size {
                        table::write_row(&mut out, run, deltas.get(&run.profile).copied())?;
                    }
                }
                write_real(&mut out, &paths, &entry.sha)?;
            }
            None if entry.log_exists => writeln!(
                out,
                "{} {}  (running or failed, see results/<sha>.log)",
                entry.short, entry.subject
            )?,
            None => writeln!(out, "{} {}  (not run)", entry.short, entry.subject)?,
        }
    }

    Ok(())
}

fn write_real(out: &mut impl Write, paths: &Paths, sha: &str) -> Result<()> {
    let mut splits = vec![Split::Dev];
    if !is_agent() {
        splits.push(Split::Holdout);
    }
    for split in splits {
        let Some(results) = RealResults::load(paths, sha, split)? else {
            continue;
        };
        for run in &results.runs {
            let label = match split {
                Split::Dev => "real",
                Split::Holdout => "held-out",
            };
            writeln!(
                out,
                "  {:<16} {:<10} {:>8} {:>6.3} {:>6.3} {:>6.3} {:>7} {:>6} {:>15} {:>9.2}",
                label,
                run.dataset,
                run.records,
                run.counts.precision(),
                run.counts.recall(),
                run.counts.f1(),
                "",
                "",
                run.domain,
                run.ms
            )?;
        }
    }

    Ok(())
}
