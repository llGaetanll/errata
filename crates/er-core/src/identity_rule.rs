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
    distinct: Vec<Vec<(Field, Vec<u8>)>>,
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
            distinct: config
                .distinct
                .iter()
                .map(|rule| {
                    rule.iter()
                        .map(|(field, names)| {
                            let levels = names
                                .iter()
                                .map(|name| position(*field, name))
                                .collect::<Result<_>>()?;
                            Ok((*field, levels))
                        })
                        .collect::<Result<_>>()
                })
                .collect::<Result<_>>()?,
        })
    }

    pub fn agrees(&self, comparison: &Comparison) -> bool {
        let agree = self.agree.iter().any(|(field, worst)| {
            comparison.levels[field.index()].is_some_and(|level| level <= *worst)
        });

        agree
            && !self.distinct.iter().any(|rule| {
                rule.iter().all(|(field, levels)| {
                    comparison.levels[field.index()].is_some_and(|level| levels.contains(&level))
                })
            })
    }

    pub fn conflicts(&self, a: &NormalizedRecord, b: &NormalizedRecord) -> bool {
        let distinct = self.distinct.iter().any(|rule| {
            rule.iter().all(|(field, levels)| {
                level(*field, a, b).is_some_and(|level| levels.contains(&level))
            })
        });
        if distinct {
            return true;
        }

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
        .map(|(field, name)| Ok((*field, position(*field, name)?)))
        .collect()
}

fn position(field: Field, name: &str) -> Result<u8> {
    let level = field
        .levels()
        .iter()
        .position(|level| *level == name)
        .with_context(|| format!("{field:?} has no level {name:?}"))?;

    Ok(level as u8)
}
