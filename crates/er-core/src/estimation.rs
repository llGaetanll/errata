use crate::Comparison;
use crate::FIELD_COUNT;
use crate::Field;
use crate::Model;
use crate::NormalizedRecord;

const SMOOTHING: f64 = 0.5;
const FLOOR: f64 = 1e-6;

pub(crate) fn estimate_u(records: &[NormalizedRecord], samples: usize) -> [Vec<f64>; FIELD_COUNT] {
    let mut counts = Field::ALL.map(|field| vec![0.0; field.levels().len()]);
    if records.len() >= 2 {
        let mut state = 0x9e37_79b9_7f4a_7c15_u64;
        let mut next = |bound: usize| (splitmix(&mut state) % bound as u64) as usize;
        for _ in 0..samples {
            let a = next(records.len());
            let b = next(records.len());
            if a == b {
                continue;
            }
            add(&mut counts, &Comparison::new(&records[a], &records[b]), 1.0);
        }
    }

    counts.map(|counts| normalize(&counts))
}

pub(crate) fn estimate_m(model: &mut Model, patterns: &[(Comparison, u64)], iterations: usize) {
    for _ in 0..iterations {
        let mut counts = Field::ALL.map(|field| vec![0.0; field.levels().len()]);
        let mut matches = 0.0;
        let mut total = 0.0;
        for (comparison, count) in patterns {
            let weight = model.probability(comparison) * *count as f64;
            add(&mut counts, comparison, weight);
            matches += weight;
            total += *count as f64;
        }
        if total == 0.0 {
            return;
        }
        model.m = counts.map(|counts| normalize(&counts));
        model.prior = (matches / total).clamp(FLOOR, 1.0 - FLOOR);
    }
}

fn add(counts: &mut [Vec<f64>; FIELD_COUNT], comparison: &Comparison, weight: f64) {
    for (field, level) in comparison.levels.iter().enumerate() {
        if let Some(level) = level {
            counts[field][usize::from(*level)] += weight;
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
