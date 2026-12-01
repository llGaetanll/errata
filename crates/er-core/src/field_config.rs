use serde::Deserialize;

use crate::Kind;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct FieldConfig {
    pub name: String,
    pub kind: Kind,
    pub m: Vec<f64>,
    pub u: Vec<f64>,
    #[serde(default)]
    pub term_frequency: bool,
}
