use std::collections::BTreeMap;
use std::collections::BTreeSet;
use std::collections::HashMap;
use std::hash::DefaultHasher;
use std::hash::Hash;
use std::hash::Hasher;

use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use serde::Deserialize;
use serde::Serialize;
use strsim::levenshtein;

use crate::Distribution;
use crate::FIELDS;
use crate::canonical::canonical;
use crate::canonical::source_value;

const RECORD_SAMPLE: usize = 50_000;
const PAIR_SAMPLE: usize = 20_000;
const RANKED: [&str; 2] = ["first_name", "last_name"];
const LENGTHS: [&str; 3] = ["first_name", "middle_name", "last_name"];

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Profile {
    pub stats: BTreeMap<String, Distribution>,
}

type Canonical = Vec<Option<String>>;

impl Profile {
    pub fn compute(
        records: &[Record],
        truth: &Partition,
        households: Option<(&[Record], &Partition)>,
    ) -> Self {
        let mut profile = Self::default();
        let canonical_records: Vec<(EntityId, u64, Canonical)> = records
            .iter()
            .filter_map(|record| {
                let entity = truth.entity_of(record.id)?;
                Some((entity, hash(&record.id.0), canonicalize(record)))
            })
            .collect();

        let mut sampled: Vec<&(EntityId, u64, Canonical)> = canonical_records.iter().collect();
        sampled.sort_by_key(|(_, order, _)| *order);
        sampled.truncate(RECORD_SAMPLE);
        profile.record_stats(sampled.iter().map(|(_, _, values)| values));
        profile.pair_stats(&canonical_records);

        let (address_records, address_truth) = households.unwrap_or((records, truth));
        let address_canonical: Vec<(EntityId, Canonical)> = address_records
            .iter()
            .filter_map(|record| Some((address_truth.entity_of(record.id)?, canonicalize(record))))
            .collect();
        profile.address_stats(&address_canonical);

        profile
    }

    fn stat(&mut self, name: &str) -> &mut Distribution {
        self.stats.entry(name.to_string()).or_default()
    }

    fn record_stats<'a>(&mut self, records: impl Iterator<Item = &'a Canonical>) {
        let mut frequencies: Vec<HashMap<String, usize>> = vec![HashMap::new(); FIELDS.len()];
        for values in records {
            for (field, value) in FIELDS.iter().zip(values) {
                let present = if value.is_some() {
                    "present"
                } else {
                    "missing"
                };
                self.stat(&format!("missing/{field}")).add(present, 1.0);
            }
            for field in LENGTHS {
                if let Some(value) = &values[index(field)] {
                    let bucket = match value.chars().count() {
                        1 => "1",
                        2..=3 => "2-3",
                        4..=6 => "4-6",
                        7..=9 => "7-9",
                        _ => "10+",
                    };
                    self.stat(&format!("length/{field}")).add(bucket, 1.0);
                }
            }
            if let Some(year) = values[index("birth_year")]
                .as_ref()
                .and_then(|year| year.parse::<u32>().ok())
            {
                self.stat("birth_decade")
                    .add(&format!("{}s", year / 10 * 10), 1.0);
            }
            if let Some(sex) = &values[index("sex")] {
                self.stat("sex").add(sex, 1.0);
            }
            for field in RANKED {
                if let Some(value) = &values[index(field)] {
                    *frequencies[index(field)].entry(value.clone()).or_default() += 1;
                }
            }
        }

        for field in RANKED {
            let mut counts: Vec<usize> = frequencies[index(field)].values().copied().collect();
            counts.sort_unstable_by(|a, b| b.cmp(a));
            for (rank, count) in counts.into_iter().enumerate() {
                let bucket = match rank {
                    0 => "top 1",
                    1..=9 => "top 2-10",
                    10..=99 => "top 11-100",
                    100..=999 => "top 101-1000",
                    _ => "rest",
                };
                self.stat(&format!("concentration/{field}"))
                    .add(bucket, count as f64);
            }
        }
    }

    fn pair_stats(&mut self, records: &[(EntityId, u64, Canonical)]) {
        let mut by_entity: BTreeMap<EntityId, Vec<(u64, &Canonical)>> = BTreeMap::new();
        for (entity, order, values) in records {
            by_entity.entry(*entity).or_default().push((*order, values));
        }
        let mut pairs: Vec<(u64, &Canonical, &Canonical)> = by_entity
            .values_mut()
            .filter(|members| members.len() >= 2)
            .map(|members| {
                members.sort_by_key(|(order, _)| *order);
                (members[0].0 ^ members[1].0, members[0].1, members[1].1)
            })
            .collect();
        pairs.sort_by_key(|(order, _, _)| *order);
        pairs.truncate(PAIR_SAMPLE);

        for (_, a, b) in pairs {
            for (position, field) in FIELDS.iter().enumerate() {
                let bucket = agreement(field, a[position].as_deref(), b[position].as_deref());
                self.stat(&format!("agreement/{field}")).add(bucket, 1.0);
            }
        }
    }

    fn address_stats(&mut self, records: &[(EntityId, Canonical)]) {
        let mut residents: BTreeMap<(String, String), BTreeMap<EntityId, Option<String>>> =
            BTreeMap::new();
        for (entity, values) in records {
            let (Some(street), Some(zip)) = (&values[index("street")], &values[index("zip")])
            else {
                continue;
            };
            residents
                .entry((street.clone(), zip.clone()))
                .or_default()
                .insert(*entity, values[index("last_name")].clone());
        }

        for people in residents.values() {
            let bucket = match people.len() {
                1 => "1",
                2 => "2",
                3 => "3",
                4 => "4",
                _ => "5+",
            };
            self.stat("residents_per_address").add(bucket, 1.0);
            if people.len() >= 2 {
                let surnames: BTreeSet<&String> = people.values().flatten().collect();
                let bucket = match surnames.len() {
                    0 | 1 => "one surname",
                    count if count == people.len() => "all different",
                    _ => "mixed",
                };
                self.stat("surnames_at_shared_address").add(bucket, 1.0);
            }
        }
    }
}

fn canonicalize(record: &Record) -> Canonical {
    FIELDS
        .iter()
        .map(|field| canonical(field, source_value(field, &record.fields)?))
        .collect()
}

fn index(field: &str) -> usize {
    FIELDS
        .iter()
        .position(|candidate| *candidate == field)
        .expect("known field")
}

fn agreement(field: &str, a: Option<&str>, b: Option<&str>) -> &'static str {
    let (a, b) = match (a, b) {
        (None, None) => return "both missing",
        (Some(_), None) | (None, Some(_)) => return "one missing",
        (Some(a), Some(b)) => (a, b),
    };
    if a == b {
        return "exact";
    }
    let close = match field {
        "birth_year" => match (a.parse::<i64>(), b.parse::<i64>()) {
            (Ok(x), Ok(y)) => (x - y).abs() <= 1,
            _ => false,
        },
        "zip" => a.len() >= 3 && b.len() >= 3 && a[..3] == b[..3],
        "first_name" | "middle_name" => {
            (a.chars().count() == 1 || b.chars().count() == 1)
                && a.chars().next() == b.chars().next()
                || levenshtein(a, b) <= 2
        }
        "street" => levenshtein(a, b) * 5 <= a.len().max(b.len()),
        _ => levenshtein(a, b) <= 2,
    };

    if close { "close" } else { "different" }
}

fn hash(value: &impl Hash) -> u64 {
    let mut hasher = DefaultHasher::new();
    value.hash(&mut hasher);

    hasher.finish()
}
