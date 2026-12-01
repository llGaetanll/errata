use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::Resolver;

pub struct Singletons;

impl Resolver for Singletons {
    fn name(&self) -> &str {
        "singletons"
    }

    fn resolve(&self, records: &[Record]) -> Partition {
        records
            .iter()
            .map(|record| (record.id, EntityId(record.id.0)))
            .collect()
    }
}
