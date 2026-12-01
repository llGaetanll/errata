use std::collections::BTreeMap;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;
use serde::Deserialize;

use crate::EstimateConfig;
use crate::Field;
use crate::FieldConfig;
use crate::IdentityConfig;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ErConfig {
    pub threshold: f64,
    pub matches_per_record: f64,
    pub max_block_size: usize,
    pub estimate: Option<EstimateConfig>,
    pub identity: IdentityConfig,
    #[serde(default)]
    pub term_frequency: Vec<Field>,
    pub fields: BTreeMap<Field, FieldConfig>,
}

impl ErConfig {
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
        for field in Field::ALL {
            let config = self
                .fields
                .get(&field)
                .with_context(|| format!("missing weights for {field:?}"))?;
            let levels = field.levels().len();
            for (name, values) in [("m", &config.m), ("u", &config.u)] {
                ensure!(
                    values.len() == levels,
                    "{field:?}.{name} needs {levels} values, one per level {:?}",
                    field.levels()
                );
                ensure!(
                    values.iter().all(|value| 0.0 < *value && *value <= 1.0),
                    "{field:?}.{name} values must be within 0..=1 and positive"
                );
            }
        }

        Ok(())
    }
}
