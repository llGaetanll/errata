use rayon::prelude::*;

use crate::Comparison;
use crate::ErrataConfig;
use crate::NormalizedRecord;
use crate::Scorer;
use crate::TermFrequency;

#[derive(Clone, Debug)]
pub struct Model {
    pub m: Vec<Vec<f64>>,
    pub u: Vec<Vec<f64>>,
    pub prior: f64,
    pub frequencies: Vec<TermFrequency>,
}

impl Model {
    pub fn from_config(config: &ErrataConfig, records: usize) -> Self {
        let prior = (config.matches_per_record / records.saturating_sub(1).max(1) as f64).min(0.5);

        Self {
            m: config.fields.iter().map(|field| field.m.clone()).collect(),
            u: config.fields.iter().map(|field| field.u.clone()).collect(),
            prior,
            frequencies: Vec::new(),
        }
    }

    pub fn log_bayes_factor(&self, comparison: &Comparison) -> f64 {
        (0..self.m.len())
            .filter_map(|field| {
                let level = usize::from(comparison.level(field)?);
                Some((self.m[field][level] / self.u[field][level]).ln())
            })
            .sum()
    }

    pub fn probability(&self, comparison: &Comparison) -> f64 {
        self.posterior(self.log_bayes_factor(comparison))
    }

    pub fn scorer(&self) -> Scorer<'_> {
        Scorer::new(self)
    }

    pub fn learn_frequencies(&mut self, fields: &[usize], records: &[NormalizedRecord]) {
        self.frequencies = fields
            .par_iter()
            .map(|&field| TermFrequency::learn(field, records))
            .collect();
    }

    fn posterior(&self, log_bayes_factor: f64) -> f64 {
        let log_odds = log_bayes_factor + (self.prior / (1.0 - self.prior)).ln();

        1.0 / (1.0 + (-log_odds).exp())
    }
}
