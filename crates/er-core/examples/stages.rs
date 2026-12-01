use std::path::Path;
use std::time::Instant;

use er_core::Comparison;
use er_core::Er;
use rayon::prelude::*;

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let records = util_csv::read_records(&Path::new(&dir).join("records.csv")).unwrap();
    let er =
        Er::from_toml(&std::fs::read_to_string("configs/resolve/default.toml").unwrap()).unwrap();
    let t = Instant::now();
    let normalized = er.normalize(&records);
    eprintln!("normalize {:?}", t.elapsed());
    let t = Instant::now();
    let pairs = er.candidate_pairs(&normalized);
    eprintln!("block {:?} {}", t.elapsed(), pairs.len());
    let t = Instant::now();
    let comparisons: Vec<Comparison> = pairs
        .par_iter()
        .map(|&(a, b)| Comparison::new(&normalized[a as usize], &normalized[b as usize]))
        .collect();
    eprintln!("compare {:?}", t.elapsed());
    let t = Instant::now();
    let _model = er.model(&normalized, &comparisons);
    eprintln!("model {:?}", t.elapsed());
    let t = Instant::now();
    use api_common::Resolver;
    er.resolve(&records);
    eprintln!("full resolve {:?}", t.elapsed());
}
