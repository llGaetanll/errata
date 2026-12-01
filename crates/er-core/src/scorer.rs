use crate::Comparison;
use crate::ErConfig;
use crate::FIELD_COUNT;
use crate::Field;

pub struct Scorer {
    weights: [Vec<f64>; FIELD_COUNT],
}

impl Scorer {
    pub fn new(config: &ErConfig) -> Self {
        let weights = Field::ALL.map(|field| {
            let field = &config.fields[&field];
            field
                .m
                .iter()
                .zip(&field.u)
                .map(|(m, u)| (m / u).log2())
                .collect()
        });

        Self { weights }
    }

    pub fn score(&self, comparison: &Comparison) -> f64 {
        comparison
            .levels
            .iter()
            .zip(&self.weights)
            .filter_map(|(level, weights)| Some(weights[usize::from((*level)?)]))
            .sum()
    }
}
