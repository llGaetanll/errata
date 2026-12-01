use std::path::Path;
use std::time::Instant;

use api_common::Resolver;
use errata_core::Errata;

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let records = util_csv::read_records(&Path::new(&dir).join("records.csv")).unwrap();
    let config = std::fs::read_to_string("configs/resolve/default.toml").unwrap();
    let errata = Errata::from_toml(&config).unwrap();

    let started = Instant::now();
    let normalized = errata.normalize(&records);
    let normalize = started.elapsed();
    let started = Instant::now();
    let pairs = errata.candidate_pairs(&normalized);
    let block = started.elapsed();
    let started = Instant::now();
    let comparisons = errata.compare(&normalized, &pairs);
    let compare = started.elapsed();
    let started = Instant::now();
    errata.model(&normalized, &comparisons);
    let model = started.elapsed();
    let started = Instant::now();
    errata.resolve(&records);
    let total = started.elapsed();

    println!("normalize {normalize:?}");
    println!("block     {block:?} ({} pairs)", pairs.len());
    println!("compare   {compare:?}");
    println!("model     {model:?}");
    println!("resolve   {total:?} end to end");
}
