use serde::Deserialize;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Field {
    FirstName,
    MiddleName,
    LastName,
    Suffix,
    Sex,
    Dob,
    Phone,
    Email,
    Street,
    City,
    Zip,
}

pub const FIELD_COUNT: usize = 11;

impl Field {
    pub const ALL: [Self; FIELD_COUNT] = [
        Self::FirstName,
        Self::MiddleName,
        Self::LastName,
        Self::Suffix,
        Self::Sex,
        Self::Dob,
        Self::Phone,
        Self::Email,
        Self::Street,
        Self::City,
        Self::Zip,
    ];

    pub fn index(self) -> usize {
        self as usize
    }

    pub fn levels(self) -> &'static [&'static str] {
        match self {
            Self::FirstName => &["exact", "fuzzy", "initial", "different"],
            Self::MiddleName => &["exact", "initial", "different"],
            Self::LastName => &["exact", "fuzzy", "different"],
            Self::Suffix | Self::Sex | Self::City => &["exact", "different"],
            Self::Dob => &["exact", "close", "same_year", "different"],
            Self::Phone => &["exact", "close", "different"],
            Self::Email => &["exact", "same_local", "different"],
            Self::Street => &["exact", "fuzzy", "different"],
            Self::Zip => &["exact", "same_prefix", "different"],
        }
    }
}
