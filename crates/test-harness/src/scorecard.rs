use std::fs;

use anyhow::Context;
use anyhow::Result;

use crate::paths::Paths;
use crate::suite_results::SuiteResults;

pub struct Scorecard {
    pub results: SuiteResults,
    pub resolver: String,
}

impl Scorecard {
    pub fn load(paths: &Paths, sha: &str, resolver: &str) -> Result<Self> {
        let path = paths.results.join(format!("{sha}.json"));
        let text = fs::read_to_string(&path)
            .with_context(|| format!("no results for {sha} at {}", path.display()))?;

        Ok(Self {
            results: serde_json::from_str(&text)?,
            resolver: resolver.to_string(),
        })
    }

    pub fn mean_f1(&self, size: usize) -> Option<f64> {
        let scores: Vec<f64> = self.runs(size).map(|run| run.quality.f1).collect();

        (!scores.is_empty()).then(|| scores.iter().sum::<f64>() / scores.len() as f64)
    }

    pub fn worst_ms(&self, size: usize) -> Option<f64> {
        self.runs(size)
            .map(|run| run.perf.median_ms)
            .max_by(f64::total_cmp)
    }

    pub fn largest_size(&self) -> Option<usize> {
        self.results
            .runs
            .iter()
            .filter(|run| run.resolver == self.resolver)
            .map(|run| run.size)
            .max()
    }

    fn runs(&self, size: usize) -> impl Iterator<Item = &crate::run_result::RunResult> {
        self.results
            .runs
            .iter()
            .filter(move |run| run.resolver == self.resolver && run.size == size)
    }
}
