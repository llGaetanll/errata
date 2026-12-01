use std::collections::HashMap;

use rayon::prelude::*;

use crate::Comparison;
use crate::Model;
use crate::NormalizedRecord;
use crate::Schema;

const SMOOTHING: f64 = 0.5;
const FLOOR: f64 = 1e-6;

type Counts = Vec<Vec<f64>>;

pub(crate) fn estimate_u(
    schema: &Schema,
    records: &[NormalizedRecord],
    samples: usize,
    prior: &Counts,
    prior_pairs: f64,
) -> Counts {
    let samples: Vec<(usize, usize)> = if records.len() >= 2 {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = |bound: usize| (splitmix(&mut state) % bound as u64) as usize;
        (0..samples)
            .map(|_| (next(records.len()), next(records.len())))
            .filter(|(a, b)| a != b)
            .collect()
    } else {
        Vec::new()
    };
    let counts = samples
        .par_iter()
        .fold(
            || zero(schema),
            |mut counts, &(a, b)| {
                add(&mut counts, &schema.compare(&records[a], &records[b]), 1.0);
                counts
            },
        )
        .reduce(
            || zero(schema),
            |mut left, right| {
                for (left, right) in left.iter_mut().zip(right) {
                    for (left, right) in left.iter_mut().zip(right) {
                        *left += right;
                    }
                }
                left
            },
        );

    let pairs = records.len() as f64 * records.len().saturating_sub(1) as f64 / 2.0;
    counts
        .iter()
        .zip(prior)
        .map(|(counts, prior)| {
            let observed: f64 = counts.iter().sum();
            let evidence = observed.min(pairs);
            counts
                .iter()
                .zip(prior)
                .map(|(count, prior)| {
                    let rate = if observed > 0.0 {
                        count / observed
                    } else {
                        0.0
                    };
                    ((rate * evidence + prior * prior_pairs) / (evidence + prior_pairs)).max(FLOOR)
                })
                .collect()
        })
        .collect()
}

pub(crate) fn estimate_m(
    schema: &Schema,
    model: &mut Model,
    comparisons: &[Comparison],
    iterations: usize,
) {
    let mut patterns: HashMap<Comparison, u64> = HashMap::new();
    for comparison in comparisons {
        *patterns.entry(*comparison).or_default() += 1;
    }
    let total = comparisons.len() as f64;
    if total == 0.0 {
        return;
    }

    for _ in 0..iterations {
        let mut counts = zero(schema);
        let mut matches = 0.0;
        for (comparison, count) in &patterns {
            let weight = model.probability(comparison) * *count as f64;
            add(&mut counts, comparison, weight);
            matches += weight;
        }
        model.m = counts.iter().map(|counts| normalize(counts)).collect();
        model.prior = (matches / total).clamp(FLOOR, 1.0 - FLOOR);
    }
}

fn zero(schema: &Schema) -> Counts {
    (0..schema.len())
        .map(|field| vec![0.0; schema.kind(field).levels().len()])
        .collect()
}

fn add(counts: &mut Counts, comparison: &Comparison, weight: f64) {
    for (field, counts) in counts.iter_mut().enumerate() {
        if let Some(level) = comparison.level(field) {
            counts[usize::from(level)] += weight;
        }
    }
}

fn normalize(counts: &[f64]) -> Vec<f64> {
    let total: f64 = counts.iter().sum::<f64>() + SMOOTHING * counts.len() as f64;

    counts
        .iter()
        .map(|count| ((count + SMOOTHING) / total).max(FLOOR))
        .collect()
}

fn splitmix(state: &mut u64) -> u64 {
    *state = state.wrapping_add(0x9e37_79b9_7f4a_7c15);
    let mut z = *state;
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);

    z ^ (z >> 31)
}
