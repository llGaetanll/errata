use anyhow::Result;
use anyhow::ensure;
use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConfig {
    pub mean_records_per_person: f64,
    pub typo_rate: f64,
    pub missing_rate: f64,
    pub sources: Vec<String>,
}

impl GenConfig {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.mean_records_per_person >= 1.0,
            "mean_records_per_person must be at least 1"
        );
        ensure!(
            (0.0..=1.0).contains(&self.typo_rate),
            "typo_rate must be within 0..=1"
        );
        ensure!(
            (0.0..=1.0).contains(&self.missing_rate),
            "missing_rate must be within 0..=1"
        );
        ensure!(!self.sources.is_empty(), "sources must not be empty");

        Ok(())
    }
}
