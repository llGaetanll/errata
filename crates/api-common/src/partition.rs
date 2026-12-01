use std::collections::BTreeMap;

use crate::EntityId;
use crate::RecordId;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Partition {
    assignments: BTreeMap<RecordId, EntityId>,
}

impl Partition {
    pub fn assign(&mut self, record: RecordId, entity: EntityId) {
        self.assignments.insert(record, entity);
    }

    pub fn entity_of(&self, record: RecordId) -> Option<EntityId> {
        self.assignments.get(&record).copied()
    }

    pub fn len(&self) -> usize {
        self.assignments.len()
    }

    pub fn is_empty(&self) -> bool {
        self.assignments.is_empty()
    }

    pub fn iter(&self) -> impl Iterator<Item = (RecordId, EntityId)> + '_ {
        self.assignments
            .iter()
            .map(|(record, entity)| (*record, *entity))
    }
}

impl FromIterator<(RecordId, EntityId)> for Partition {
    fn from_iter<I: IntoIterator<Item = (RecordId, EntityId)>>(iter: I) -> Self {
        Self {
            assignments: iter.into_iter().collect(),
        }
    }
}
