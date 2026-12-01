use std::collections::HashMap;

use crate::NormalizedRecord;

const MISSING: u32 = u32::MAX;

#[derive(Clone, Debug)]
pub struct TermFrequency {
    pub field: usize,
    terms: Vec<u32>,
    rates: Vec<f64>,
}

impl TermFrequency {
    pub(crate) fn learn(field: usize, records: &[NormalizedRecord]) -> Self {
        let mut ids: HashMap<&str, u32> = HashMap::new();
        let mut counts: Vec<f64> = Vec::new();
        let terms = records
            .iter()
            .map(|record| {
                let Some(value) = record.text(field) else {
                    return MISSING;
                };
                let id = *ids.entry(value).or_insert_with(|| {
                    counts.push(0.0);
                    (counts.len() - 1) as u32
                });
                counts[id as usize] += 1.0;
                id
            })
            .collect();
        let total: f64 = counts.iter().sum();

        Self {
            field,
            terms,
            rates: counts.into_iter().map(|count| count / total).collect(),
        }
    }

    pub fn rates(&self) -> &[f64] {
        &self.rates
    }

    pub fn shared_term(&self, a: usize, b: usize) -> Option<usize> {
        let term = self.terms[a];

        (term != MISSING && term == self.terms[b]).then_some(term as usize)
    }
}
