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
use crate::Schema;
use crate::blocking::Blocking;
use crate::clusters::Clusters;
use crate::estimation::estimate_m;
use crate::estimation::estimate_u;

pub struct Er {
    config: ErConfig,
    schema: Schema,
    normalizer: Normalizer,
    blocking: Blocking,
    identity: IdentityRule,
    term_frequency: Vec<usize>,
}

impl Er {
    pub fn new(config: ErConfig) -> Result<Self> {
        let schema = Schema::new(&config.fields, &config.swaps)?;

        Ok(Self {
            normalizer: Normalizer::new(&config.fields),
            blocking: Blocking::new(&config.blocking, &schema, config.max_block_size)?,
            identity: IdentityRule::new(&config.identity, &schema)?,
            term_frequency: (0..schema.len())
                .filter(|&field| config.fields[field].term_frequency)
                .collect(),
            schema,
            config,
        })
    }

    pub fn from_toml(text: &str) -> Result<Self> {
        Self::new(ErConfig::parse(text)?)
    }

    pub fn schema(&self) -> &Schema {
        &self.schema
    }

    pub fn identity(&self) -> &IdentityRule {
        &self.identity
    }

    pub fn normalize(&self, records: &[Record]) -> Vec<NormalizedRecord> {
        records
            .par_iter()
            .map(|record| self.normalizer.normalize(record))
            .collect()
    }

    pub fn candidate_pairs(&self, records: &[NormalizedRecord]) -> Vec<(u32, u32)> {
        self.blocking.candidate_pairs(records)
    }

    pub fn compare(&self, records: &[NormalizedRecord], pairs: &[(u32, u32)]) -> Vec<Comparison> {
        pairs
            .par_iter()
            .map(|&(a, b)| {
                self.schema
                    .compare(&records[a as usize], &records[b as usize])
            })
            .collect()
    }

    pub fn model(&self, records: &[NormalizedRecord], comparisons: &[Comparison]) -> Model {
        let mut model = Model::from_config(&self.config, records.len());
        model.learn_frequencies(&self.term_frequency, records);
        if let Some(estimate) = &self.config.estimate {
            model.u = estimate_u(
                &self.schema,
                records,
                estimate.u_samples,
                &model.u,
                estimate.u_prior_pairs,
            );
            if estimate.iterations > 0 {
                model.prior = estimate.initial_prior;
                estimate_m(&self.schema, &mut model, comparisons, estimate.iterations);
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
        let pairs = self.candidate_pairs(&normalized);
        let comparisons = self.compare(&normalized, &pairs);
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
                (probability >= self.config.threshold
                    && self.identity.agrees(comparison)
                    && !self.identity.conflicts_in(comparison))
                .then_some((probability, a, b))
            })
            .collect();
        matches.par_sort_by(|x, y| y.0.total_cmp(&x.0).then((x.1, x.2).cmp(&(y.1, y.2))));

        let mut clusters = Clusters::new(normalized.len());
        for (_, a, b) in matches {
            clusters.merge_unless_conflict(a, b, &normalized, &self.schema, &self.identity);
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
