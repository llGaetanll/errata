use std::collections::BTreeMap;

use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityConfig {
    pub agree: BTreeMap<String, String>,
    pub conflict: BTreeMap<String, String>,
    #[serde(default)]
    pub distinct: Vec<BTreeMap<String, Vec<String>>>,
}
