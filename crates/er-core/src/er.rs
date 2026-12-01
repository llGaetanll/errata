use std::collections::HashMap;
use std::collections::hash_map::Entry;

use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::Resolution;
use api_common::Resolver;

use crate::Date;
use crate::Normalizer;
use crate::union_find::UnionFind;

#[derive(Default)]
pub struct Er {
    normalizer: Normalizer,
}

impl Resolver for Er {
    fn name(&self) -> &str {
        "er"
    }

    fn resolve(&self, records: &[Record]) -> Resolution {
        let normalized: Vec<_> = records
            .iter()
            .map(|record| self.normalizer.normalize(record))
            .collect();
        let mut clusters = UnionFind::new(normalized.len());
        let mut owners: HashMap<(&str, &str, Date), usize> = HashMap::new();
        for (index, record) in normalized.iter().enumerate() {
            let Some(last) = &record.last_name else {
                continue;
            };
            for first in &record.first_name_forms {
                for date in &record.dob {
                    match owners.entry((first, last, *date)) {
                        Entry::Occupied(owner) => clusters.union(index, *owner.get()),
                        Entry::Vacant(slot) => {
                            slot.insert(index);
                        }
                    }
                }
            }
        }

        records
            .iter()
            .enumerate()
            .map(|(index, record)| (record.id, EntityId(clusters.find(index) as u64)))
            .collect::<Partition>()
            .into()
    }
}
