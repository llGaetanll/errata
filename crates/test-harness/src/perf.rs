use serde::Deserialize;
use serde::Serialize;

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct Perf {
    pub median_ms: f64,
    pub records_per_sec: f64,
    #[serde(alias = "peak_heap_bytes")]
    pub peak_memory_bytes: usize,
    pub repeats: usize,
    #[serde(default)]
    pub candidate_pairs: Option<u64>,
}
