use std::collections::HashMap;

use anyhow::Result;
use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::Resolution;
use api_common::Resolver;

use crate::Comparison;
use crate::ErConfig;
use crate::IdentityRule;
use crate::Model;
use crate::NormalizedRecord;
use crate::Normalizer;
use crate::blocking::candidate_pairs;
use crate::clusters::Clusters;
use crate::estimation::estimate_m;
use crate::estimation::estimate_u;

pub struct Er {
    config: ErConfig,
    normalizer: Normalizer,
    identity: IdentityRule,
}

impl Er {
    pub fn new(config: ErConfig) -> Result<Self> {
        Ok(Self {
            normalizer: Normalizer::new(),
            identity: IdentityRule::new(&config.identity)?,
            config,
        })
    }

    pub fn from_toml(text: &str) -> Result<Self> {
        Self::new(ErConfig::parse(text)?)
    }

    pub fn normalize(&self, records: &[Record]) -> Vec<NormalizedRecord> {
        records
            .iter()
            .map(|record| self.normalizer.normalize(record))
            .collect()
    }

    pub fn candidate_pairs(&self, records: &[NormalizedRecord]) -> Vec<(u32, u32)> {
        candidate_pairs(records, self.config.max_block_size)
    }

    pub fn model(&self, records: &[NormalizedRecord], patterns: &[(Comparison, u64)]) -> Model {
        let mut model = Model::from_config(&self.config, records.len());
        if let Some(estimate) = &self.config.estimate {
            model.u = estimate_u(records, estimate.u_samples);
            if estimate.iterations > 0 {
                model.prior = estimate.initial_prior;
                estimate_m(&mut model, patterns, estimate.iterations);
            }
        }

        model
    }
}

impl Resolver for Er {
    fn name(&self) -> &str {
        "er"
    }

    fn resolve(&self, records: &[Record]) -> Resolution {
        let normalized = self.normalize(records);
        let pairs = candidate_pairs(&normalized, self.config.max_block_size);

        let mut ids: HashMap<Comparison, u32> = HashMap::new();
        let mut patterns: Vec<(Comparison, u64)> = Vec::new();
        let pair_patterns: Vec<u32> = pairs
            .iter()
            .map(|&(a, b)| {
                let comparison = Comparison::new(&normalized[a as usize], &normalized[b as usize]);
                let id = *ids.entry(comparison).or_insert_with(|| {
                    patterns.push((comparison, 0));
                    (patterns.len() - 1) as u32
                });
                patterns[id as usize].1 += 1;
                id
            })
            .collect();

        let model = self.model(&normalized, &patterns);
        let probabilities: Vec<Option<f64>> = patterns
            .iter()
            .map(|(comparison, _)| {
                let probability = model.probability(comparison);
                (probability >= self.config.threshold && self.identity.agrees(comparison))
                    .then_some(probability)
            })
            .collect();
        let mut matches: Vec<(f64, u32, u32)> = pairs
            .iter()
            .zip(&pair_patterns)
            .filter_map(|(&(a, b), &pattern)| Some((probabilities[pattern as usize]?, a, b)))
            .collect();
        matches.sort_by(|x, y| y.0.total_cmp(&x.0));

        let mut clusters = Clusters::new(normalized.len());
        for (_, a, b) in matches {
            clusters.merge_unless_conflict(a, b, &normalized, &self.identity);
        }

        Resolution {
            partition: records
                .iter()
                .enumerate()
                .map(|(index, record)| {
                    (record.id, EntityId(u64::from(clusters.find(index as u32))))
                })
                .collect::<Partition>(),
            candidate_pairs: Some(pairs.len() as u64),
        }
    }
}
