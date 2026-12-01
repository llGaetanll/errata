use std::collections::HashMap;

use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::Resolution;
use api_common::Resolver;

pub struct ExactFields {
    name: String,
    fields: Vec<String>,
}

impl ExactFields {
    pub fn new(name: &str, fields: &[&str]) -> Self {
        Self {
            name: name.to_string(),
            fields: fields.iter().map(|field| field.to_string()).collect(),
        }
    }
}

impl Resolver for ExactFields {
    fn name(&self) -> &str {
        &self.name
    }

    fn resolve(&self, records: &[Record]) -> Resolution {
        let mut entities: HashMap<Vec<&str>, EntityId> = HashMap::new();
        let mut partition = Partition::default();
        let mut next = 0;
        for record in records {
            let key: Option<Vec<&str>> = self
                .fields
                .iter()
                .map(|field| record.field(field))
                .collect();
            let fresh = EntityId(next);
            let entity = match key {
                Some(key) => *entities.entry(key).or_insert(fresh),
                None => fresh,
            };
            if entity == fresh {
                next += 1;
            }
            partition.assign(record.id, entity);
        }

        partition.into()
    }
}
