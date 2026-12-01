use rand::Rng;
use rand::distr::Distribution;
use rand::distr::weighted::WeightedIndex;

pub(crate) struct Ranked<T> {
    items: Vec<T>,
    index: WeightedIndex<f64>,
}

impl<T> Ranked<T> {
    pub(crate) fn new(items: Vec<T>) -> Self {
        let weights = (1..=items.len()).map(|rank| 1.0 / rank as f64);
        let index = WeightedIndex::new(weights).expect("ranked tables are non-empty");

        Self { items, index }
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
