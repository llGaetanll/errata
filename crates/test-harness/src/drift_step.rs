pub struct DriftStep {
    pub short: String,
    pub subject: String,
    pub generator: Option<String>,
    pub synthetic: Option<f64>,
    pub dev: Option<f64>,
    pub holdout: Option<f64>,
    pub drift: f64,
}
