use std::collections::BTreeMap;

use serde::Deserialize;

use crate::DateFormat;
use crate::Field;
use crate::NoiseConfig;
use crate::PhoneFormat;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SourceConfig {
    pub name: String,
    pub weight: f64,
    pub years: [u32; 2],
    #[serde(default)]
    pub min_age: u32,
    #[serde(default)]
    pub snapshots: bool,
    pub fields: Vec<Field>,
    pub date_format: DateFormat,
    pub phone_format: PhoneFormat,
    #[serde(default)]
    pub uppercase: bool,
    #[serde(default)]
    pub abbreviate_street: f64,
    #[serde(default)]
    pub bare_unit: f64,
    #[serde(default)]
    pub directional_dropped: f64,
    #[serde(default)]
    pub missing_rate: f64,
    #[serde(default)]
    pub missing: BTreeMap<Field, f64>,
    #[serde(default)]
    pub withheld: BTreeMap<Field, f64>,
    #[serde(default)]
    pub recent_missing: BTreeMap<Field, f64>,
    #[serde(default)]
    pub unknown: BTreeMap<Field, String>,
    #[serde(default)]
    pub middle_initial: f64,
    #[serde(default)]
    pub legacy_initial: f64,
    #[serde(default)]
    pub initial_completed: f64,
    #[serde(default)]
    pub first_initial: f64,
    #[serde(default)]
    pub maiden_middle: f64,
    #[serde(default)]
    pub maiden_appended: f64,
    #[serde(default)]
    pub removed: f64,
    #[serde(default)]
    pub duplicate: f64,
    #[serde(default)]
    pub lingering: f64,
    #[serde(default)]
    pub deceased_removed: f64,
    #[serde(default)]
    pub moved_away: f64,
    #[serde(default)]
    pub reregister: f64,
    #[serde(default)]
    pub rekeyed: f64,
    #[serde(default)]
    pub aged_snapshots: bool,
    #[serde(default)]
    pub validated_address: bool,
    #[serde(default)]
    pub validated_phone: bool,
    #[serde(default)]
    pub undated: f64,
    #[serde(default)]
    pub undated_living: f64,
    #[serde(default)]
    pub undated_kept: f64,
    #[serde(default)]
    pub year_misread: f64,
    #[serde(default)]
    pub year_only: f64,
    #[serde(default)]
    pub noise: NoiseConfig,
}

impl SourceConfig {
    pub(crate) fn missing_rate(&self, field: Field) -> f64 {
        self.missing
            .get(&field)
            .copied()
            .unwrap_or(self.missing_rate)
    }

    pub(crate) fn withheld_rate(&self, field: Field) -> f64 {
        self.withheld.get(&field).copied().unwrap_or(0.0)
    }
}
