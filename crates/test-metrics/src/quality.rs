use std::collections::BTreeMap;
use std::collections::HashMap;

use api_common::EntityId;
use api_common::Partition;
use serde::Deserialize;
use serde::Serialize;

use crate::MetricsError;

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Quality {
    pub precision: f64,
    pub recall: f64,
    pub f1: f64,
    pub b3_precision: f64,
    pub b3_recall: f64,
    pub b3_f1: f64,
    pub predicted_entities: usize,
    pub true_entities: usize,
}

impl Quality {
    pub fn measure(predicted: &Partition, truth: &Partition) -> Result<Self, MetricsError> {
        let mut cells: BTreeMap<(EntityId, EntityId), u64> = BTreeMap::new();
        let mut predicted_sizes: HashMap<EntityId, u64> = HashMap::new();
        let mut true_sizes: HashMap<EntityId, u64> = HashMap::new();
        for (record, true_entity) in truth.iter() {
            let predicted_entity = predicted
                .entity_of(record)
                .ok_or(MetricsError::Missing(record))?;
            *cells.entry((predicted_entity, true_entity)).or_default() += 1;
            *predicted_sizes.entry(predicted_entity).or_default() += 1;
            *true_sizes.entry(true_entity).or_default() += 1;
        }

        if predicted.len() != truth.len()
            && let Some((record, _)) = predicted
                .iter()
                .find(|(record, _)| truth.entity_of(*record).is_none())
        {
            return Err(MetricsError::Extra(record));
        }

        let true_positives: u64 = cells.values().map(|&n| pairs(n)).sum();
        let predicted_pairs: u64 = predicted_sizes.values().map(|&n| pairs(n)).sum();
        let true_pairs: u64 = true_sizes.values().map(|&n| pairs(n)).sum();
        let precision = ratio(true_positives as f64, predicted_pairs as f64);
        let recall = ratio(true_positives as f64, true_pairs as f64);

        let mut b3_precision_sum = 0.0;
        let mut b3_recall_sum = 0.0;
        for (&(predicted_entity, true_entity), &n) in &cells {
            let n = n as f64;
            b3_precision_sum += n * n / predicted_sizes[&predicted_entity] as f64;
            b3_recall_sum += n * n / true_sizes[&true_entity] as f64;
        }
        let total = truth.len() as f64;
        let b3_precision = ratio(b3_precision_sum, total);
        let b3_recall = ratio(b3_recall_sum, total);

        Ok(Self {
            precision,
            recall,
            f1: harmonic(precision, recall),
            b3_precision,
            b3_recall,
            b3_f1: harmonic(b3_precision, b3_recall),
            predicted_entities: predicted_sizes.len(),
            true_entities: true_sizes.len(),
        })
    }
}

fn pairs(n: u64) -> u64 {
    n * n.saturating_sub(1) / 2
}

fn ratio(numerator: f64, denominator: f64) -> f64 {
    if denominator == 0.0 {
        1.0
    } else {
        numerator / denominator
    }
}

fn harmonic(a: f64, b: f64) -> f64 {
    if a + b == 0.0 {
        0.0
    } else {
        2.0 * a * b / (a + b)
    }
}
