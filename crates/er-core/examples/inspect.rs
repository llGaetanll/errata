use std::collections::HashMap;
use std::path::Path;

use er_core::Comparison;
use er_core::Er;
use er_core::Field;

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let records = util_csv::read_records(&Path::new(&dir).join("records.csv")).unwrap();
    let truth = util_csv::read_partition(&Path::new(&dir).join("truth.csv")).unwrap();
    let er =
        Er::from_toml(&std::fs::read_to_string("configs/resolve/default.toml").unwrap()).unwrap();
    let normalized = er.normalize(&records);
    let pairs = er.candidate_pairs(&normalized);
    let mut counts: HashMap<Comparison, u64> = HashMap::new();
    let mut true_matches = 0;
    for &(a, b) in &pairs {
        *counts
            .entry(Comparison::new(
                &normalized[a as usize],
                &normalized[b as usize],
            ))
            .or_default() += 1;
        if truth.entity_of(records[a as usize].id) == truth.entity_of(records[b as usize].id) {
            true_matches += 1;
        }
    }
    let patterns: Vec<_> = counts.into_iter().collect();
    let model = er.model(&normalized, &patterns);
    let mut false_edges: HashMap<Comparison, (u64, u64)> = HashMap::new();
    for &(a, b) in &pairs {
        let c = Comparison::new(&normalized[a as usize], &normalized[b as usize]);
        if model.probability(&c) >= 0.8 {
            let same =
                truth.entity_of(records[a as usize].id) == truth.entity_of(records[b as usize].id);
            let e = false_edges.entry(c).or_default();
            if same { e.0 += 1 } else { e.1 += 1 }
        }
    }
    let mut worst: Vec<_> = false_edges
        .into_iter()
        .filter(|(_, (_, f))| *f > 0)
        .collect();
    worst.sort_by_key(|(_, (_, f))| std::cmp::Reverse(*f));
    let total_false: u64 = worst.iter().map(|(_, (_, f))| f).sum();
    println!("false edges {total_false}");
    for (c, (t, f)) in worst.iter().take(12) {
        let levels: Vec<String> = Field::ALL
            .iter()
            .map(|field| match c.levels[field.index()] {
                Some(l) => field.levels()[l as usize][..3].to_string(),
                None => "-".into(),
            })
            .collect();
        println!(
            "false {f:>6} true {t:>6} p {:.3}  {}",
            model.probability(c),
            levels.join(" ")
        );
    }
    println!(
        "pairs {} true matches {} prior {:.4}",
        pairs.len(),
        true_matches,
        model.prior
    );
    for field in Field::ALL {
        let i = field.index();
        let w: Vec<String> = model.m[i]
            .iter()
            .zip(&model.u[i])
            .map(|(m, u)| format!("{:.3}/{:.4}={:+.1}", m, u, (m / u).log2()))
            .collect();
        println!("{:<12} {}", format!("{field:?}"), w.join("  "));
    }
}
