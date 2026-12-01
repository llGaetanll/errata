use std::collections::BTreeMap;

use serde::Deserialize;

use crate::rename::Rename;
use crate::split::Split;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RealDataset {
    pub name: String,
    pub domain: String,
    pub split: Split,
    pub dir: String,
    pub config: String,
    #[serde(default)]
    pub rename: BTreeMap<String, Rename>,
}
