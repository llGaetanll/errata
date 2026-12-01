use std::io;
use std::io::Write;

use crate::run_result::RunResult;

pub fn write_header(out: &mut impl Write) -> io::Result<()> {
    writeln!(
        out,
        "  {:<16} {:<10} {:>8} {:>6} {:>6} {:>6} {:>7} {:>6} {:>15} {:>9} {:>11} {:>8} {:>11}",
        "resolver",
        "profile",
        "size",
        "prec",
        "rec",
        "f1",
        "Δf1",
        "b3_f1",
        "entities",
        "ms",
        "rec/s",
        "mem_mb",
        "pairs"
    )
}

pub fn write_row(out: &mut impl Write, run: &RunResult, delta: Option<f64>) -> io::Result<()> {
    let quality = &run.quality;
    let delta = delta.map_or_else(|| "-".to_string(), |delta| format!("{delta:+.3}"));
    let entities = format!("{}/{}", quality.predicted_entities, quality.true_entities);
    writeln!(
        out,
        "  {:<16} {:<10} {:>8} {:>6.3} {:>6.3} {:>6.3} {:>7} {:>6.3} {:>15} {:>9.2} {:>11.0} {:>8.1} {:>11}",
        run.resolver,
        run.profile,
        run.size,
        quality.precision,
        quality.recall,
        quality.f1,
        delta,
        quality.b3_f1,
        entities,
        run.perf.median_ms,
        run.perf.records_per_sec,
        run.perf.peak_memory_bytes as f64 / 1_048_576.0,
        run.perf
            .candidate_pairs
            .map_or_else(|| "-".to_string(), |pairs| pairs.to_string())
    )
}
