use serde::Deserialize;

use crate::Transform;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct BlockingConfig {
    pub name: String,
    pub parts: Vec<KeyPart>,
    #[serde(default)]
    pub unordered: bool,
}

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct KeyPart {
    pub field: String,
    #[serde(default)]
    pub transform: Transform,
}
