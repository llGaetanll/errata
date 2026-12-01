use std::collections::BTreeMap;
use std::collections::HashMap;

use crate::Comparison;
use crate::ErConfig;
use crate::FIELD_COUNT;
use crate::Field;
use crate::NormalizedRecord;

#[derive(Clone, Debug)]
pub struct Model {
    pub m: [Vec<f64>; FIELD_COUNT],
    pub u: [Vec<f64>; FIELD_COUNT],
    pub prior: f64,
    pub frequencies: BTreeMap<Field, HashMap<String, f64>>,
}

impl Model {
    pub fn from_config(config: &ErConfig, records: usize) -> Self {
        let prior = (config.matches_per_record / records.saturating_sub(1).max(1) as f64).min(0.5);

        Self {
            m: Field::ALL.map(|field| config.fields[&field].m.clone()),
            u: Field::ALL.map(|field| config.fields[&field].u.clone()),
            prior,
            frequencies: BTreeMap::new(),
        }
    }

    pub fn log_bayes_factor(&self, comparison: &Comparison) -> f64 {
        comparison
            .levels
            .iter()
            .enumerate()
            .filter_map(|(field, level)| {
                let level = usize::from((*level)?);
                Some((self.m[field][level] / self.u[field][level]).ln())
            })
            .sum()
    }

    pub fn probability(&self, comparison: &Comparison) -> f64 {
        self.posterior(self.log_bayes_factor(comparison))
    }

    pub fn pair_probability(
        &self,
        comparison: &Comparison,
        a: &NormalizedRecord,
        b: &NormalizedRecord,
    ) -> f64 {
        let mut log_bayes_factor = self.log_bayes_factor(comparison);
        for (field, frequencies) in &self.frequencies {
            let index = field.index();
            if comparison.levels[index] != Some(0) {
                continue;
            }
            let (Some(value), Some(other)) = (a.text(*field), b.text(*field)) else {
                continue;
            };
            if value != other {
                continue;
            }
            if let Some(frequency) = frequencies.get(value) {
                log_bayes_factor += (self.u[index][0] / frequency).ln();
            }
        }

        self.posterior(log_bayes_factor)
    }

    pub fn learn_frequencies(&mut self, fields: &[Field], records: &[NormalizedRecord]) {
        for field in fields {
            let mut counts: HashMap<&str, f64> = HashMap::new();
            for record in records {
                if let Some(value) = record.text(*field) {
                    *counts.entry(value).or_default() += 1.0;
                }
            }
            let total: f64 = counts.values().sum();
            self.frequencies.insert(
                *field,
                counts
                    .into_iter()
                    .map(|(value, count)| (value.to_string(), count / total))
                    .collect(),
            );
        }
    }

    fn posterior(&self, log_bayes_factor: f64) -> f64 {
        let log_odds = log_bayes_factor + (self.prior / (1.0 - self.prior)).ln();

        1.0 / (1.0 + (-log_odds).exp())
    }
}
