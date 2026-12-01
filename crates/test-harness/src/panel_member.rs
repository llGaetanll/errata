use serde::Deserialize;
use toml::Table;

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PanelMember {
    pub label: String,
    pub sha: String,
    #[serde(default)]
    pub set: Table,
}
