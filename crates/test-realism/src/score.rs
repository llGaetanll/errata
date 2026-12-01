use serde::Deserialize;
use serde::Serialize;

use crate::Profile;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct Score {
    pub realism: f64,
    pub distances: Vec<(String, f64)>,
}

impl Score {
    pub fn compare(reference: &Profile, candidate: &Profile) -> Self {
        let mut distances: Vec<(String, f64)> = reference
            .stats
            .iter()
            .map(|(name, distribution)| {
                let other = candidate.stats.get(name).cloned().unwrap_or_default();
                (name.clone(), distribution.distance(&other))
            })
            .collect();
        distances.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        let mean = if distances.is_empty() {
            1.0
        } else {
            distances.iter().map(|(_, distance)| distance).sum::<f64>() / distances.len() as f64
        };

        Self {
            realism: 1.0 - mean,
            distances,
        }
    }
}
