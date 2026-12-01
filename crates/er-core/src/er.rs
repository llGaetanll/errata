use anyhow::Result;
use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::Resolution;
use api_common::Resolver;
use rayon::prelude::*;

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
            .par_iter()
            .map(|record| self.normalizer.normalize(record))
            .collect()
    }

    pub fn candidate_pairs(&self, records: &[NormalizedRecord]) -> Vec<(u32, u32)> {
        candidate_pairs(records, self.config.max_block_size)
    }

    pub fn model(&self, records: &[NormalizedRecord], comparisons: &[Comparison]) -> Model {
        let mut model = Model::from_config(&self.config, records.len());
        model.learn_frequencies(&self.config.term_frequency, records);
        if let Some(estimate) = &self.config.estimate {
            model.u = estimate_u(
                records,
                estimate.u_samples,
                &model.u,
                estimate.u_prior_pairs,
            );
            if estimate.iterations > 0 {
                model.prior = estimate.initial_prior;
                estimate_m(&mut model, comparisons, estimate.iterations);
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
        let comparisons: Vec<Comparison> = pairs
            .par_iter()
            .map(|&(a, b)| Comparison::new(&normalized[a as usize], &normalized[b as usize]))
            .collect();
        let model = self.model(&normalized, &comparisons);

        let mut matches: Vec<(f64, u32, u32)> = pairs
            .par_iter()
            .zip(&comparisons)
            .filter_map(|(&(a, b), comparison)| {
                let probability = model.pair_probability(
                    comparison,
                    &normalized[a as usize],
                    &normalized[b as usize],
                );
                (probability >= self.config.threshold && self.identity.agrees(comparison))
                    .then_some((probability, a, b))
            })
            .collect();
        matches.par_sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));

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
