use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

use anyhow::Result;
use anyhow::ensure;
use rayon::prelude::*;

use crate::BlockingConfig;
use crate::NormalizedRecord;
use crate::Schema;
use crate::Transform;

struct Rule {
    name: String,
    parts: Vec<(usize, Transform)>,
    unordered: bool,
}

pub(crate) struct Blocking {
    rules: Vec<Rule>,
    max_block_size: usize,
}

impl Blocking {
    pub(crate) fn new(
        configs: &[BlockingConfig],
        schema: &Schema,
        max_block_size: usize,
    ) -> Result<Self> {
        ensure!(!configs.is_empty(), "blocking must have at least one key");
        let rules = configs
            .iter()
            .map(|config| {
                ensure!(
                    !config.parts.is_empty(),
                    "blocking key {} has no parts",
                    config.name
                );
                Ok(Rule {
                    name: config.name.clone(),
                    parts: config
                        .parts
                        .iter()
                        .map(|part| Ok((schema.index(&part.field)?, part.transform)))
                        .collect::<Result<_>>()?,
                    unordered: config.unordered,
                })
            })
            .collect::<Result<_>>()?;

        Ok(Self {
            rules,
            max_block_size,
        })
    }

    pub(crate) fn candidate_pairs(&self, records: &[NormalizedRecord]) -> Vec<(u32, u32)> {
        let mut keys: Vec<(u64, u32)> = records
            .par_iter()
            .enumerate()
            .flat_map_iter(|(index, record)| {
                self.keys(record)
                    .into_iter()
                    .map(move |key| (key, index as u32))
            })
            .collect();
        keys.par_sort_unstable();
        keys.dedup();

        let mut pairs: Vec<(u32, u32)> = keys
            .par_chunk_by(|a, b| a.0 == b.0)
            .filter(|block| block.len() <= self.max_block_size)
            .flat_map_iter(|block| {
                block
                    .iter()
                    .enumerate()
                    .flat_map(move |(position, &(_, a))| {
                        block[position + 1..]
                            .iter()
                            .map(move |&(_, b)| (a.min(b), a.max(b)))
                    })
            })
            .collect();
        pairs.par_sort_unstable();
        pairs.dedup();

        pairs
    }

    fn keys(&self, record: &NormalizedRecord) -> Vec<u64> {
        let mut keys = Vec::new();
        for rule in &self.rules {
            let parts: Vec<Vec<String>> = rule
                .parts
                .iter()
                .map(|(field, transform)| {
                    record
                        .value(*field)
                        .map(|value| transform.apply(value))
                        .unwrap_or_default()
                })
                .collect();
            for mut combination in combinations(&parts) {
                if rule.unordered {
                    combination.sort_unstable();
                }
                keys.push(hash(&(&rule.name, combination)));
            }
        }

        keys
    }
}

fn combinations(parts: &[Vec<String>]) -> Vec<Vec<&str>> {
    let mut combinations: Vec<Vec<&str>> = vec![Vec::new()];
    for values in parts {
        combinations = combinations
            .into_iter()
            .flat_map(|prefix| {
                values.iter().map(move |value| {
                    let mut next = prefix.clone();
                    next.push(value.as_str());
                    next
                })
            })
            .collect();
    }

    combinations
}

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);

    hasher.finish()
}
