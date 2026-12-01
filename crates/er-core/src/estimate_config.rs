use serde::Deserialize;

#[derive(Clone, Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct EstimateConfig {
    pub u_samples: usize,
    pub iterations: usize,
    pub initial_prior: f64,
    pub u_prior_pairs: f64,
}
