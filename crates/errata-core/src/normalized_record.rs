use api_common::RecordId;

use crate::Value;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizedRecord {
    pub id: RecordId,
    pub values: Vec<Option<Value>>,
}

impl NormalizedRecord {
    pub fn value(&self, field: usize) -> Option<&Value> {
        self.values[field].as_ref()
    }

    pub fn text(&self, field: usize) -> Option<&str> {
        self.value(field)?.text()
    }
}
