use anyhow::Result;
use anyhow::ensure;
use serde::Deserialize;

use crate::PopulationConfig;
use crate::SourceConfig;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct GenConfig {
    pub mean_records_per_person: f64,
    pub start_year: u32,
    pub end_year: u32,
    pub population: PopulationConfig,
    pub sources: Vec<SourceConfig>,
}

impl GenConfig {
    pub fn validate(&self) -> Result<()> {
        ensure!(
            self.mean_records_per_person >= 1.0,
            "mean_records_per_person must be at least 1"
        );
        ensure!(
            self.start_year < self.end_year && self.end_year >= 1940,
            "start_year must precede end_year"
        );
        ensure!(
            self.population.children_mean >= 0.0,
            "children_mean must not be negative"
        );
        for (name, value) in self.population.rates() {
            rate(name, value)?;
        }

        ensure!(!self.sources.is_empty(), "sources must not be empty");
        for source in &self.sources {
            let name = &source.name;
            ensure!(source.weight > 0.0, "{name}: weight must be positive");
            ensure!(
                !source.fields.is_empty(),
                "{name}: fields must not be empty"
            );
            let [from, to] = source.years;
            ensure!(
                self.start_year <= from && from <= to && to <= self.end_year,
                "{name}: years must lie within start_year..=end_year"
            );
            rate("abbreviate_street", source.abbreviate_street)?;
            rate("bare_unit", source.bare_unit)?;
            rate("directional_dropped", source.directional_dropped)?;
            rate("middle_initial", source.middle_initial)?;
            rate("legacy_initial", source.legacy_initial)?;
            rate("initial_completed", source.initial_completed)?;
            rate("first_initial", source.first_initial)?;
            rate("maiden_middle", source.maiden_middle)?;
            rate("maiden_appended", source.maiden_appended)?;
            rate("moved_away", source.moved_away)?;
            rate("missing_rate", source.missing_rate)?;
            for (field, value) in &source.missing {
                rate(field.name(), *value)?;
            }
            for (field, value) in &source.withheld {
                rate(field.name(), *value)?;
            }
            for (field, value) in &source.recent_missing {
                rate(field.name(), *value)?;
            }
            for (noise, value) in source.noise.rates() {
                rate(noise, value)?;
            }
        }

        Ok(())
    }
}

fn rate(name: &str, value: f64) -> Result<()> {
    ensure!((0.0..=1.0).contains(&value), "{name} must be within 0..=1");

    Ok(())
}
