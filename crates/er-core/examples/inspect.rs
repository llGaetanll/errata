use std::collections::HashMap;
use std::collections::HashSet;
use std::path::Path;

use api_common::EntityId;
use er_core::Comparison;
use er_core::Er;
use er_core::Field;
use er_core::IdentityRule;

fn main() {
    let dir = std::env::args().nth(1).unwrap();
    let records = util_csv::read_records(&Path::new(&dir).join("records.csv")).unwrap();
    let truth = util_csv::read_partition(&Path::new(&dir).join("truth.csv")).unwrap();
    let config = std::fs::read_to_string("configs/resolve/default.toml").unwrap();
    let er = Er::from_toml(&config).unwrap();
    let identity = IdentityRule::new(&er_core::ErConfig::parse(&config).unwrap().identity).unwrap();
    let entity = |index: u32| truth.entity_of(records[index as usize].id).unwrap();

    let normalized = er.normalize(&records);
    let pairs = er.candidate_pairs(&normalized);
    let comparisons: Vec<Comparison> = pairs
        .iter()
        .map(|&(a, b)| Comparison::new(&normalized[a as usize], &normalized[b as usize]))
        .collect();
    let model = er.model(&normalized, &comparisons);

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
        Field::ALL
            .iter()
            .map(|field| match comparison.levels[field.index()] {
                Some(level) => field.levels()[usize::from(level)][..3].to_string(),
                None => "-".to_string(),
            })
            .collect::<Vec<_>>()
            .join(" ")
    };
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
                        Comparison::new(&normalized[a as usize], &normalized[b as usize]);
                    *unblocked.entry(comparison).or_default() += 1;
                }
            }
        }
    }

    let mut missed: HashMap<(&str, Comparison), u64> = HashMap::new();
    let mut false_matches: HashMap<Comparison, u64> = HashMap::new();
    for (&(a, b), comparison) in pairs.iter().zip(&comparisons) {
        let same = entity(a) == entity(b);
        let probable =
            model.pair_probability(comparison, &normalized[a as usize], &normalized[b as usize])
                >= 0.8;
        let agrees = identity.agrees(comparison);
        match (same, probable, agrees) {
            (true, false, _) => *missed.entry(("low score", *comparison)).or_default() += 1,
            (true, true, false) => *missed.entry(("no identity", *comparison)).or_default() += 1,
            (false, true, true) => *false_matches.entry(*comparison).or_default() += 1,
            _ => {}
        }
    }

    println!("fields: first middle last suffix sex dob phone email street city zip");
    let mut unblocked: Vec<_> = unblocked.into_iter().collect();
    unblocked.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    println!("true pairs never compared");
    for (comparison, count) in unblocked.iter().take(12) {
        println!(
            "  {count:>6} p {:.3}  {}",
            model.probability(comparison),
            describe(comparison)
        );
    }
    let mut missed: Vec<_> = missed.into_iter().collect();
    missed.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    let mut totals: HashMap<&str, u64> = HashMap::new();
    for ((reason, _), count) in &missed {
        *totals.entry(reason).or_default() += count;
    }
    println!("missed candidate matches {totals:?}");
    for ((reason, comparison), count) in missed.iter().take(10) {
        println!(
            "  {count:>6} {reason:<11} p {:.3}  {}",
            model.probability(comparison),
            describe(comparison)
        );
    }
    let mut false_matches: Vec<_> = false_matches.into_iter().collect();
    false_matches.sort_by_key(|(_, count)| std::cmp::Reverse(*count));
    println!(
        "false match edges {}",
        false_matches.iter().map(|(_, count)| count).sum::<u64>()
    );
    for (comparison, count) in false_matches.iter().take(10) {
        println!(
            "  {count:>6} p {:.3}  {}",
            model.probability(comparison),
            describe(comparison)
        );
    }
}
