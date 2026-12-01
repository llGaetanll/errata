use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use serde::Deserialize;

use crate::BlockingConfig;
use crate::EstimateConfig;
use crate::FieldConfig;
use crate::IdentityConfig;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErrataConfig {
    pub threshold: f64,
    pub matches_per_record: f64,
    pub max_block_size: usize,
    pub estimate: Option<EstimateConfig>,
    #[serde(default)]
    pub swaps: Vec<[String; 2]>,
    pub identity: IdentityConfig,
    pub blocking: Vec<BlockingConfig>,
    pub fields: Vec<FieldConfig>,
}

impl ErrataConfig {
    pub fn parse(text: &str) -> Result<Self> {
        let config: Self = toml::from_str(text).context("parsing resolver config")?;
        config.validate()?;

        Ok(config)
    }

    fn validate(&self) -> Result<()> {
        ensure!(
            0.0 < self.threshold && self.threshold < 1.0,
            "threshold must be within 0..1"
        );
        ensure!(
            self.matches_per_record > 0.0,
            "matches_per_record must be positive"
        );
        ensure!(
            self.max_block_size >= 2,
            "max_block_size must be at least 2"
        );
        if let Some(estimate) = &self.estimate {
            ensure!(
                0.0 < estimate.initial_prior && estimate.initial_prior < 1.0,
                "estimate.initial_prior must be within 0..1"
            );
        }
        for field in &self.fields {
            let levels = field.kind.levels();
            for (name, values) in [("m", &field.m), ("u", &field.u)] {
                ensure!(
                    values.len() == levels.len(),
                    "{}.{name} needs {} values, one per level {levels:?}",
                    field.name,
                    levels.len()
                );
                ensure!(
                    values.iter().all(|value| 0.0 < *value && *value <= 1.0),
                    "{}.{name} values must be positive and at most 1",
                    field.name
                );
            }
        }

        Ok(())
    }
}
