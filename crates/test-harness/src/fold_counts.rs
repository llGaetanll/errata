use std::collections::HashMap;

use anyhow::Context;
use anyhow::Result;
use api_common::EntityId;
use api_common::Partition;

use crate::pair_counts::PairCounts;

pub fn fold_counts(
    predicted: &Partition,
    truth: &Partition,
    folds: u64,
) -> Result<(PairCounts, Vec<PairCounts>)> {
    let fold_of =
        |entity: EntityId| entity.0.wrapping_mul(0x9E37_79B9_7F4A_7C15).rotate_left(29) % folds;
    let mut cells: HashMap<(EntityId, EntityId), u64> = HashMap::new();
    let mut predicted_sizes: HashMap<EntityId, u64> = HashMap::new();
    let mut predicted_in_fold: HashMap<(EntityId, u64), u64> = HashMap::new();
    let mut true_sizes: HashMap<EntityId, u64> = HashMap::new();
    for (record, true_entity) in truth.iter() {
        let predicted_entity = predicted
            .entity_of(record)
            .with_context(|| format!("the resolver left out record {}", record.0))?;
        *cells.entry((predicted_entity, true_entity)).or_default() += 1;
        *predicted_sizes.entry(predicted_entity).or_default() += 1;
        *predicted_in_fold
            .entry((predicted_entity, fold_of(true_entity)))
            .or_default() += 1;
        *true_sizes.entry(true_entity).or_default() += 1;
    }

    let mut total = PairCounts::default();
    let mut by_fold = vec![PairCounts::default(); folds as usize];
    for (&(_, true_entity), &n) in &cells {
        total.true_positives += pairs(n);
        by_fold[fold_of(true_entity) as usize].true_positives += pairs(n);
    }
    for &n in predicted_sizes.values() {
        total.predicted += pairs(n);
    }
    for (&(_, fold), &n) in &predicted_in_fold {
        by_fold[fold as usize].predicted += pairs(n);
    }
    for (&entity, &n) in &true_sizes {
        total.truth += pairs(n);
        by_fold[fold_of(entity) as usize].truth += pairs(n);
    }

    Ok((total, by_fold))
}

fn pairs(n: u64) -> u64 {
    n * n.saturating_sub(1) / 2
}
