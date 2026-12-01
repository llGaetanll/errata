use api_common::EntityId;
use api_common::Partition;
use api_common::Record;
use api_common::Resolution;
use api_common::Resolver;

pub struct OneEntity;

impl Resolver for OneEntity {
    fn name(&self) -> &str {
        "one-entity"
    }

    fn resolve(&self, records: &[Record]) -> Resolution {
        records
            .iter()
            .map(|record| (record.id, EntityId(0)))
            .collect::<Partition>()
            .into()
    }
}
