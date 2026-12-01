use api_common::Partition;
use api_common::Record;

pub struct Dataset {
    pub records: Vec<Record>,
    pub truth: Partition,
}
