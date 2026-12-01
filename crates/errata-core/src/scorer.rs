use crate::Comparison;
use crate::Model;
use crate::TermFrequency;

pub struct Scorer<'a> {
    weights: Vec<Vec<f64>>,
    adjustments: Vec<(&'a TermFrequency, Vec<f64>)>,
    prior_log_odds: f64,
}

impl<'a> Scorer<'a> {
    pub(crate) fn new(model: &'a Model) -> Self {
        Self {
            weights: model
                .m
                .iter()
                .zip(&model.u)
                .map(|(m, u)| m.iter().zip(u).map(|(m, u)| (m / u).ln()).collect())
                .collect(),
            adjustments: model
                .frequencies
                .iter()
                .map(|frequency| {
                    let exact = model.u[frequency.field][0];
                    let adjustments = frequency
                        .rates()
                        .iter()
                        .map(|rate| (exact / rate).ln())
                        .collect();
                    (frequency, adjustments)
                })
                .collect(),
            prior_log_odds: (model.prior / (1.0 - model.prior)).ln(),
        }
    }

    pub fn pair_probability(&self, comparison: &Comparison, a: usize, b: usize) -> f64 {
        let mut log_bayes_factor: f64 = self
            .weights
            .iter()
            .enumerate()
            .filter_map(|(field, weights)| Some(weights[usize::from(comparison.level(field)?)]))
            .sum();
        for (frequency, adjustments) in &self.adjustments {
            if comparison.level(frequency.field) != Some(0) {
                continue;
            }
            if let Some(term) = frequency.shared_term(a, b) {
                log_bayes_factor += adjustments[term];
            }
        }

        1.0 / (1.0 + (-(log_bayes_factor + self.prior_log_odds)).exp())
    }
}
