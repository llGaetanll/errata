use std::path::Path;
use std::time::Instant;

use api_common::Resolver;
use er_core::Er;

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let records = util_csv::read_records(&Path::new(&dir).join("records.csv")).unwrap();
    let config = std::fs::read_to_string("configs/resolve/default.toml").unwrap();
    let er = Er::from_toml(&config).unwrap();

    let started = Instant::now();
    let normalized = er.normalize(&records);
    let normalize = started.elapsed();
    let started = Instant::now();
    let pairs = er.candidate_pairs(&normalized);
    let block = started.elapsed();
    let started = Instant::now();
    let comparisons = er.compare(&normalized, &pairs);
    let compare = started.elapsed();
    let started = Instant::now();
    er.model(&normalized, &comparisons);
    let model = started.elapsed();
    let started = Instant::now();
    er.resolve(&records);
    let total = started.elapsed();

    println!("normalize {normalize:?}");
    println!("block     {block:?} ({} pairs)", pairs.len());
    println!("compare   {compare:?}");
    println!("model     {model:?}");
    println!("resolve   {total:?} end to end");
}
