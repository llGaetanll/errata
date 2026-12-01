use compact_str::CompactString;

use crate::Date;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Value {
    Text(CompactString),
    Name {
        name: CompactString,
        forms: Vec<CompactString>,
    },
    Dates(Vec<Date>),
}

impl Value {
    pub fn text(&self) -> Option<&str> {
        match self {
            Self::Text(text) => Some(text),
            Self::Name { name, .. } => Some(name),
            Self::Dates(_) => None,
        }
    }
}
