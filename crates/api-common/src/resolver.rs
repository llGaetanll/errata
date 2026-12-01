use crate::Partition;
use crate::Record;

pub trait Resolver {
    fn name(&self) -> &str;

    fn resolve(&self, records: &[Record]) -> Partition;
}
