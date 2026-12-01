use api_common::Record;

use crate::FieldConfig;
use crate::Kind;
use crate::NormalizedRecord;
use crate::nicknames::Nicknames;

pub struct Normalizer {
    fields: Vec<(String, Kind)>,
    nicknames: Nicknames,
}

impl Normalizer {
    pub fn new(fields: &[FieldConfig]) -> Self {
        Self {
            fields: fields
                .iter()
                .map(|field| (field.name.clone(), field.kind))
                .collect(),
            nicknames: Nicknames::load(),
        }
    }

    pub fn normalize(&self, record: &Record) -> NormalizedRecord {
        NormalizedRecord {
            id: record.id,
            values: self
                .fields
                .iter()
                .map(|(name, kind)| {
                    let raw = record.field(name)?.trim();
                    if raw.is_empty() {
                        return None;
                    }
                    kind.normalize(raw, &self.nicknames)
                })
                .collect(),
        }
    }
}
