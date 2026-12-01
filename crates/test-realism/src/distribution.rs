use std::collections::BTreeMap;

use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Distribution {
    pub counts: BTreeMap<String, f64>,
}

impl Distribution {
    pub fn add(&mut self, bucket: &str, weight: f64) {
        *self.counts.entry(bucket.to_string()).or_default() += weight;
    }

    pub fn total(&self) -> f64 {
        self.counts.values().sum()
    }

    pub fn share(&self, bucket: &str) -> f64 {
        let total = self.total();
        if total == 0.0 {
            return 0.0;
        }

        self.counts.get(bucket).copied().unwrap_or(0.0) / total
    }

    pub fn distance(&self, other: &Self) -> f64 {
        let buckets: std::collections::BTreeSet<&String> =
            self.counts.keys().chain(other.counts.keys()).collect();

        buckets
            .into_iter()
            .map(|bucket| (self.share(bucket) - other.share(bucket)).abs())
            .sum::<f64>()
            / 2.0
    }
}
