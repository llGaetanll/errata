use std::collections::BTreeMap;

use serde::Deserialize;

use crate::Field;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityConfig {
    pub agree: BTreeMap<Field, String>,
    pub conflict: BTreeMap<Field, String>,
    #[serde(default)]
    pub distinct: Vec<BTreeMap<Field, Vec<String>>>,
}
