use serde::Deserialize;
use serde::Serialize;

use crate::run_result::RunResult;

#[derive(Debug, Serialize, Deserialize)]
pub struct SuiteResults {
    pub sha: String,
    pub generator_version: u32,
    pub budget_secs: u64,
    pub elapsed_secs: f64,
    pub max_size: Option<usize>,
    pub runs: Vec<RunResult>,
}
