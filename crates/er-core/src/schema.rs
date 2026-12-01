use anyhow::Context;
use anyhow::Result;
use anyhow::ensure;

use crate::Comparison;
use crate::FieldConfig;
use crate::Kind;
use crate::MAX_FIELDS;
use crate::NormalizedRecord;

pub struct Schema {
    names: Vec<String>,
    kinds: Vec<Kind>,
    swaps: Vec<(usize, usize)>,
}

impl Schema {
    pub fn new(fields: &[FieldConfig], swaps: &[[String; 2]]) -> Result<Self> {
        ensure!(!fields.is_empty(), "fields must not be empty");
        ensure!(
            fields.len() <= MAX_FIELDS,
            "at most {MAX_FIELDS} fields are supported"
        );
        let mut schema = Self {
            names: Vec::new(),
            kinds: Vec::new(),
            swaps: Vec::new(),
        };
        for field in fields {
            ensure!(
                !schema.names.contains(&field.name),
                "field {} is declared twice",
                field.name
            );
            schema.names.push(field.name.clone());
            schema.kinds.push(field.kind);
        }
        for [a, b] in swaps {
            schema.swaps.push((schema.index(a)?, schema.index(b)?));
        }

        Ok(schema)
    }

    pub fn len(&self) -> usize {
        self.names.len()
    }

    pub fn is_empty(&self) -> bool {
        self.names.is_empty()
    }

    pub fn name(&self, field: usize) -> &str {
        &self.names[field]
    }

    pub fn kind(&self, field: usize) -> Kind {
        self.kinds[field]
    }

    pub fn index(&self, name: &str) -> Result<usize> {
        self.names
            .iter()
            .position(|candidate| candidate == name)
            .with_context(|| format!("no field named {name}"))
    }

    pub fn level_index(&self, field: usize, name: &str) -> Result<u8> {
        let level = self
            .kind(field)
            .levels()
            .iter()
            .position(|level| *level == name)
            .with_context(|| format!("field {} has no level {name}", self.name(field)))?;

        Ok(level as u8)
    }

    pub fn compare(&self, a: &NormalizedRecord, b: &NormalizedRecord) -> Comparison {
        Comparison::from_levels((0..self.len()).map(|field| self.level(field, a, b)))
    }

    pub fn level(&self, field: usize, a: &NormalizedRecord, b: &NormalizedRecord) -> Option<u8> {
        let (x, y) = (a.value(field)?, b.value(field)?);
        if self.swapped(field, a, b) {
            return Some(0);
        }

        Some(self.kinds[field].compare(x, y))
    }

    fn swapped(&self, field: usize, a: &NormalizedRecord, b: &NormalizedRecord) -> bool {
        self.swaps.iter().any(|&(p, q)| {
            (field == p || field == q)
                && a.text(p).is_some()
                && a.text(q).is_some()
                && a.text(p) != a.text(q)
                && a.text(p) == b.text(q)
                && a.text(q) == b.text(p)
        })
    }
}
