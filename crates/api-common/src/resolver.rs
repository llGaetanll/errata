use crate::Record;
use crate::Resolution;

pub trait Resolver {
    fn name(&self) -> &str;

    fn resolve(&self, records: &[Record]) -> Resolution;
}
