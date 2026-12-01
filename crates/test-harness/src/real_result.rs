use serde::Deserialize;
use serde::Serialize;

use crate::pair_counts::PairCounts;
use crate::split::Split;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RealResult {
    pub dataset: String,
    pub domain: String,
    pub split: Split,
    pub records: usize,
    pub counts: PairCounts,
    pub folds: Vec<PairCounts>,
    pub ms: f64,
}
