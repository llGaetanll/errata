use std::fs;
use std::path::PathBuf;

use anyhow::Context;
use anyhow::Result;
use serde::Deserialize;
use serde::Serialize;

use crate::paths::Paths;
use crate::real_result::RealResult;
use crate::split::Split;

#[derive(Debug, Default, Serialize, Deserialize)]
pub struct RealResults {
    pub sha: String,
    pub runs: Vec<RealResult>,
}

impl RealResults {
    pub fn path(paths: &Paths, sha: &str, split: Split) -> PathBuf {
        match split {
            Split::Dev => paths.results.join("real").join(format!("{sha}.json")),
            Split::Holdout => paths.state.join("holdout").join(format!("{sha}.json")),
        }
    }

    pub fn load(paths: &Paths, sha: &str, split: Split) -> Result<Option<Self>> {
        let path = Self::path(paths, sha, split);
        if !path.exists() {
            return Ok(None);
        }
        let text = fs::read_to_string(&path)?;

        serde_json::from_str(&text)
            .map(Some)
            .with_context(|| format!("parsing {}", path.display()))
    }

    pub fn save(&self, paths: &Paths, split: Split) -> Result<()> {
        let path = Self::path(paths, &self.sha, split);
        if let Some(dir) = path.parent() {
            fs::create_dir_all(dir)?;
        }
        let partial = path.with_extension("json.partial");
        fs::write(&partial, serde_json::to_string_pretty(self)?)?;
        fs::rename(&partial, &path)?;

        Ok(())
    }

    pub fn mean_f1(&self, domain: &str) -> Option<f64> {
        let scores: Vec<f64> = self
            .runs
            .iter()
            .filter(|run| run.domain == domain)
            .map(|run| run.counts.f1())
            .collect();

        (!scores.is_empty()).then(|| scores.iter().sum::<f64>() / scores.len() as f64)
    }

    pub fn mean_change(&self, earlier: &Self, domain: &str) -> Option<f64> {
        let changes: Vec<f64> = self
            .runs
            .iter()
            .filter(|run| run.domain == domain)
            .filter_map(|run| Some(run.counts.f1() - earlier.get(&run.dataset)?.counts.f1()))
            .collect();

        (!changes.is_empty()).then(|| changes.iter().sum::<f64>() / changes.len() as f64)
    }

    pub fn get(&self, dataset: &str) -> Option<&RealResult> {
        self.runs.iter().find(|run| run.dataset == dataset)
    }
}
