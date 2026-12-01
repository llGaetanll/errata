use anyhow::Result;
use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::Resolution;
use api_common::Resolver;

use crate::Comparison;
use crate::ErConfig;
use crate::Normalizer;
use crate::Scorer;
use crate::blocking::candidate_pairs;
use crate::union_find::UnionFind;

pub struct Er {
    config: ErConfig,
    normalizer: Normalizer,
    scorer: Scorer,
}

impl Er {
    pub fn new(config: ErConfig) -> Self {
        Self {
            scorer: Scorer::new(&config),
            normalizer: Normalizer::new(),
            config,
        }
    }

    pub fn from_toml(text: &str) -> Result<Self> {
        Ok(Self::new(ErConfig::parse(text)?))
    }

    fn cutoff(&self, records: usize) -> f64 {
        let prior =
            (self.config.matches_per_record / records.saturating_sub(1).max(1) as f64).min(0.5);
        let threshold = self.config.threshold;

        (threshold / (1.0 - threshold)).log2() - (prior / (1.0 - prior)).log2()
    }
}

impl Resolver for Er {
    fn name(&self) -> &str {
        "er"
    }

    fn resolve(&self, records: &[Record]) -> Resolution {
        let normalized: Vec<_> = records
            .iter()
            .map(|record| self.normalizer.normalize(record))
            .collect();
        let pairs = candidate_pairs(&normalized, self.config.max_block_size);
        let cutoff = self.cutoff(records.len());

        let mut clusters = UnionFind::new(normalized.len());
        for &(a, b) in &pairs {
            let (a, b) = (a as usize, b as usize);
            let comparison = Comparison::new(&normalized[a], &normalized[b]);
            if self.scorer.score(&comparison) >= cutoff {
                clusters.union(a, b);
            }
        }

        Resolution {
            partition: records
                .iter()
                .enumerate()
                .map(|(index, record)| (record.id, EntityId(clusters.find(index) as u64)))
                .collect::<Partition>(),
            candidate_pairs: Some(pairs.len() as u64),
        }
    }
}
