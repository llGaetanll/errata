use serde::Deserialize;
use serde::Serialize;
use test_metrics::Quality;

use crate::perf::Perf;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct RunResult {
    pub resolver: String,
    pub profile: String,
    pub size: usize,
    pub quality: Quality,
    pub perf: Perf,
}
