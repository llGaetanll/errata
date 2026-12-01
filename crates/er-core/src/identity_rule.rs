use std::collections::BTreeMap;

use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;

use crate::Comparison;
use crate::Field;
use crate::IdentityConfig;
use crate::NormalizedRecord;
use crate::comparison::level;

#[derive(Clone, Debug)]
pub struct IdentityRule {
    agree: Vec<(Field, u8)>,
    conflict: Vec<(Field, u8)>,
}

impl IdentityRule {
    pub fn new(config: &IdentityConfig) -> Result<Self> {
        ensure!(
            !config.agree.is_empty(),
            "identity.agree must name at least one field"
        );

        Ok(Self {
            agree: levels(&config.agree)?,
            conflict: levels(&config.conflict)?,
        })
    }

    pub fn agrees(&self, comparison: &Comparison) -> bool {
        self.agree.iter().any(|(field, worst)| {
            comparison.levels[field.index()].is_some_and(|level| level <= *worst)
        })
    }

    pub fn conflicts(&self, a: &NormalizedRecord, b: &NormalizedRecord) -> bool {
        let mut compared = false;
        for (field, worst) in &self.conflict {
            if let Some(level) = level(*field, a, b) {
                if level <= *worst {
                    return false;
                }
                compared = true;
            }
        }

        compared
    }
}

fn levels(fields: &BTreeMap<Field, String>) -> Result<Vec<(Field, u8)>> {
    fields
        .iter()
        .map(|(field, name)| {
            let level = field
                .levels()
                .iter()
                .position(|level| level == name)
                .with_context(|| format!("{field:?} has no level {name:?}"))?;
            Ok((*field, level as u8))
        })
        .collect()
}
