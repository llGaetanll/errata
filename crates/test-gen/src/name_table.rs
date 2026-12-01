use rand::Rng;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;

pub(crate) struct NameTable {
    names: Vec<&'static str>,
    index: WeightedIndex<f64>,
}

impl NameTable {
    pub(crate) fn ranked(text: &'static str) -> Self {
        let names: Vec<&str> = text
            .lines()
            .map(str::trim)
            .filter(|line| !line.is_empty())
            .collect();
        let weights = (1..=names.len()).map(|rank| 1.0 / rank as f64);
        let index = WeightedIndex::new(weights).expect("name tables are non-empty");

        Self { names, index }
    }

    pub(crate) fn sample(&self, rng: &mut impl Rng) -> &'static str {
        self.names[self.index.sample(rng)]
    }
}
