use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MemberScore {
    pub label: String,
    pub synthetic: f64,
    pub real: f64,
}
