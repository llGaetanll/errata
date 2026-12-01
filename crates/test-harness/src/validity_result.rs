use serde::Deserialize;
use serde::Serialize;

use crate::member_score::MemberScore;

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct ValidityResult {
    pub sha: String,
    pub mae: f64,
    pub spearman: f64,
    pub members: Vec<MemberScore>,
}

impl ValidityResult {
    pub fn new(sha: &str, members: Vec<MemberScore>) -> Self {
        let n = members.len() as f64;
        let mae = members
            .iter()
            .map(|member| (member.synthetic - member.real).abs())
            .sum::<f64>()
            / n.max(1.0);
        let synthetic: Vec<f64> = members.iter().map(|member| member.synthetic).collect();
        let real: Vec<f64> = members.iter().map(|member| member.real).collect();

        Self {
            sha: sha.to_string(),
            mae,
            spearman: pearson(&ranks(&synthetic), &ranks(&real)),
            members,
        }
    }
}

fn ranks(values: &[f64]) -> Vec<f64> {
    let mut order: Vec<usize> = (0..values.len()).collect();
    order.sort_by(|&a, &b| values[a].total_cmp(&values[b]));
    let mut ranks = vec![0.0; values.len()];
    let mut start = 0;
    while start < order.len() {
        let mut end = start;
        while end + 1 < order.len() && values[order[end + 1]] == values[order[start]] {
            end += 1;
        }
        let rank = (start + end) as f64 / 2.0;
        for &index in &order[start..=end] {
            ranks[index] = rank;
        }
        start = end + 1;
    }

    ranks
}

fn pearson(x: &[f64], y: &[f64]) -> f64 {
    let n = x.len() as f64;
    let (mx, my) = (x.iter().sum::<f64>() / n, y.iter().sum::<f64>() / n);
    let covariance: f64 = x.iter().zip(y).map(|(a, b)| (a - mx) * (b - my)).sum();
    let spread = |values: &[f64], mean: f64| {
        values
            .iter()
            .map(|v| (v - mean).powi(2))
            .sum::<f64>()
            .sqrt()
    };
    let denominator = spread(x, mx) * spread(y, my);
    if denominator == 0.0 {
        return 0.0;
    }

    covariance / denominator
}
