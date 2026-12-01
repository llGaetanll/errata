use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
pub struct PairCounts {
    pub true_positives: u64,
    pub predicted: u64,
    pub truth: u64,
}

impl PairCounts {
    pub fn precision(&self) -> f64 {
        ratio(self.true_positives, self.predicted)
    }

    pub fn recall(&self) -> f64 {
        ratio(self.true_positives, self.truth)
    }

    pub fn f1(&self) -> f64 {
        let (precision, recall) = (self.precision(), self.recall());
        if precision + recall == 0.0 {
            return 0.0;
        }

        2.0 * precision * recall / (precision + recall)
    }
}

fn ratio(numerator: u64, denominator: u64) -> f64 {
    if denominator == 0 {
        return 0.0;
    }

    numerator as f64 / denominator as f64
}
