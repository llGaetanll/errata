use rand::Rng;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;

pub(crate) struct Weighted<T> {
    items: Vec<T>,
    index: WeightedIndex<f64>,
}

impl<T> Weighted<T> {
    pub(crate) fn new(items: Vec<T>, weights: Vec<f64>) -> Self {
        let index =
            WeightedIndex::new(weights).expect("weighted tables are non-empty and positive");

        Self { items, index }
    }

    pub(crate) fn ranked(items: Vec<T>) -> Self {
        let weights = (1..=items.len()).map(|rank| 1.0 / rank as f64).collect();

        Self::new(items, weights)
    }

    pub(crate) fn sample(&self, rng: &mut impl Rng) -> &T {
        &self.items[self.index.sample(rng)]
    }
}

pub(crate) fn lines(text: &'static str) -> Vec<&'static str> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect()
}
