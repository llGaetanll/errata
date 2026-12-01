use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Rename {
    pub to: String,
    pub kind: String,
    pub m: Vec<f64>,
    pub u: Vec<f64>,
    pub levels: BTreeMap<String, String>,
}
