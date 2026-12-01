use std::collections::BTreeMap;

use anyhow::Result;
use anyhow::ensure;

use crate::Comparison;
use crate::IdentityConfig;
use crate::MAX_FIELDS;
use crate::NormalizedRecord;
use crate::Schema;

#[derive(Clone, Debug)]
pub struct IdentityRule {
    agree: Vec<(usize, u8)>,
    conflict: Vec<(usize, u8)>,
    distinct: Vec<Vec<(usize, Vec<u8>)>>,
}

impl IdentityRule {
    pub fn new(config: &IdentityConfig, schema: &Schema) -> Result<Self> {
        ensure!(
            !config.agree.is_empty(),
            "identity.agree must name at least one field"
        );
        let distinct = config
            .distinct
            .iter()
            .map(|rule| {
                rule.iter()
                    .map(|(name, levels)| {
                        let field = schema.index(name)?;
                        let levels = levels
                            .iter()
                            .map(|level| schema.level_index(field, level))
                            .collect::<Result<_>>()?;
                        Ok((field, levels))
                    })
                    .collect::<Result<_>>()
            })
            .collect::<Result<_>>()?;

        Ok(Self {
            agree: levels(&config.agree, schema)?,
            conflict: levels(&config.conflict, schema)?,
            distinct,
        })
    }

    pub fn agrees(&self, comparison: &Comparison) -> bool {
        let agree = self.agree.iter().any(|(field, worst)| {
            comparison
                .level(*field)
                .is_some_and(|level| level <= *worst)
        });

        agree
            && !self.distinct.iter().any(|rule| {
                rule.iter().all(|(field, levels)| {
                    comparison
                        .level(*field)
                        .is_some_and(|level| levels.contains(&level))
                })
            })
    }

    pub fn conflicts(&self, schema: &Schema, a: &NormalizedRecord, b: &NormalizedRecord) -> bool {
        let mut known = [None; MAX_FIELDS];

        self.conflicts_at(|field| *known[field].get_or_insert_with(|| schema.level(field, a, b)))
    }

    pub fn conflicts_in(&self, comparison: &Comparison) -> bool {
        self.conflicts_at(|field| comparison.level(field))
    }

    fn conflicts_at(&self, mut level: impl FnMut(usize) -> Option<u8>) -> bool {
        let distinct = self.distinct.iter().any(|rule| {
            rule.iter()
                .all(|(field, levels)| level(*field).is_some_and(|level| levels.contains(&level)))
        });
        if distinct {
            return true;
        }

        let mut compared = false;
        for (field, worst) in &self.conflict {
            if let Some(level) = level(*field) {
                if level <= *worst {
                    return false;
                }
                compared = true;
            }
        }

        compared
    }
}

fn levels(fields: &BTreeMap<String, String>, schema: &Schema) -> Result<Vec<(usize, u8)>> {
    fields
        .iter()
        .map(|(name, level)| {
            let field = schema.index(name)?;
            Ok((field, schema.level_index(field, level)?))
        })
        .collect()
}
