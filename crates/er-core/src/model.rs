use crate::Comparison;
use crate::ErConfig;
use crate::FIELD_COUNT;
use crate::Field;

#[derive(Clone, Debug)]
pub struct Model {
    pub m: [Vec<f64>; FIELD_COUNT],
    pub u: [Vec<f64>; FIELD_COUNT],
    pub prior: f64,
}

impl Model {
    pub fn from_config(config: &ErConfig, records: usize) -> Self {
        let prior = (config.matches_per_record / records.saturating_sub(1).max(1) as f64).min(0.5);

        Self {
            m: Field::ALL.map(|field| config.fields[&field].m.clone()),
            u: Field::ALL.map(|field| config.fields[&field].u.clone()),
            prior,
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
        let log_odds = self.log_bayes_factor(comparison) + (self.prior / (1.0 - self.prior)).ln();

        1.0 / (1.0 + (-log_odds).exp())
    }
}
