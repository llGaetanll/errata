use serde::Deserialize;
use serde::Serialize;

use crate::run_result::RunResult;

#[derive(Debug, Serialize, Deserialize)]
pub struct SuiteResults {
    pub sha: String,
    #[serde(default)]
    pub generator: Option<String>,
    #[serde(default)]
    pub generator_version: Option<u32>,
    pub budget_secs: u64,
    pub elapsed_secs: f64,
    pub max_size: Option<usize>,
    pub runs: Vec<RunResult>,
}

impl SuiteResults {
    pub fn generator_label(&self) -> String {
        match (&self.generator, self.generator_version) {
            (Some(generator), _) => generator.clone(),
            (None, Some(version)) => format!("v{version}"),
            (None, None) => "unknown".to_string(),
        }
    }
}
