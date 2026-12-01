use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;

use api_common::EntityId;
use errata_core::Comparison;
use errata_core::Errata;

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let records = util_csv::read_records(&Path::new(&dir).join("records.csv")).unwrap();
    let truth = util_csv::read_partition(&Path::new(&dir).join("truth.csv")).unwrap();
    let config = std::fs::read_to_string("configs/resolve/default.toml").unwrap();
    let errata = Errata::from_toml(&config).unwrap();
    let schema = errata.schema();
    let entity = |index: u32| truth.entity_of(records[index as usize].id).unwrap();

    let normalized = errata.normalize(&records);
    let pairs = errata.candidate_pairs(&normalized);
    let comparisons = errata.compare(&normalized, &pairs);
    let model = errata.model(&normalized, &comparisons);

    println!("prior {:.6}", model.prior);
    for field in 0..schema.len() {
        let weights: Vec<String> = schema
            .kind(field)
            .levels()
            .iter()
            .enumerate()
            .map(|(level, name)| {
                let (m, u) = (model.m[field][level], model.u[field][level]);
                format!("{name} {:+.1}", (m / u).log2())
            })
            .collect();
        println!("  {:<12} {}", schema.name(field), weights.join("  "));
    }

    let mut sizes: HashMap<EntityId, u64> = HashMap::new();
    for (_, entity) in truth.iter() {
        *sizes.entry(entity).or_default() += 1;
    }
    let true_pairs: u64 = sizes.values().map(|n| n * (n - 1) / 2).sum();
    let candidate_true: HashSet<(u32, u32)> = pairs
        .iter()
        .copied()
        .filter(|&(a, b)| entity(a) == entity(b))
        .collect();
    println!(
        "true pairs {true_pairs}, in candidates {} ({:.3})",
        candidate_true.len(),
        candidate_true.len() as f64 / true_pairs as f64
    );

    let describe = |comparison: &Comparison| {
        (0..schema.len())
            .map(|field| match comparison.level(field) {
                Some(level) => schema.kind(field).levels()[usize::from(level)][..3].to_string(),
                None => "-".to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
    let header: Vec<&str> = (0..schema.len()).map(|field| schema.name(field)).collect();
    println!("fields: {}", header.join(" "));

    let mut members: HashMap<EntityId, Vec<u32>> = HashMap::new();
    for index in 0..records.len() as u32 {
        members.entry(entity(index)).or_default().push(index);
    }
    let mut unblocked: HashMap<Comparison, u64> = HashMap::new();
    for group in members.values() {
        for (position, &a) in group.iter().enumerate() {
            for &b in &group[position + 1..] {
                if !candidate_true.contains(&(a.min(b), a.max(b))) {
                    let comparison =
                        schema.compare(&normalized[a as usize], &normalized[b as usize]);
                    *unblocked.entry(comparison).or_default() += 1;
                }
            }
        }
    }
    print_top("true pairs never compared", unblocked, &describe, &model);

    let scorer = model.scorer();
    let mut missed: HashMap<Comparison, u64> = HashMap::new();
    let mut unidentified: HashMap<Comparison, u64> = HashMap::new();
    let mut false_matches: HashMap<Comparison, u64> = HashMap::new();
    for (&(a, b), comparison) in pairs.iter().zip(&comparisons) {
        let same = entity(a) == entity(b);
        let probable = scorer.pair_probability(comparison, a as usize, b as usize) >= 0.8;
        let agrees = errata.identity().agrees(comparison);
        let bucket = match (same, probable, agrees) {
            (true, false, _) => &mut missed,
            (true, true, false) => &mut unidentified,
            (false, true, true) => &mut false_matches,
            _ => continue,
        };
        *bucket.entry(*comparison).or_default() += 1;
    }
    print_top("true matches scored too low", missed, &describe, &model);
    print_top(
        "true matches failing identity",
        unidentified,
        &describe,
        &model,
    );
    print_top("false matches", false_matches, &describe, &model);
}

fn print_top(
    title: &str,
    counts: HashMap<Comparison, u64>,
    describe: &dyn Fn(&Comparison) -> String,
    model: &errata_core::Model,
) {
    let mut counts: Vec<_> = counts.into_iter().collect();
    counts.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    println!(
        "{title}: {}",
        counts.iter().map(|(_, count)| count).sum::<u64>()
    );
    for (comparison, count) in counts.iter().take(10) {
        println!(
            "  {count:>7} p {:.3}  {}",
            model.probability(comparison),
            describe(comparison)
        );
    }
}
