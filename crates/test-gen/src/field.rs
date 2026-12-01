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
    State,
    Zip,
}

impl Field {
    pub fn name(self) -> &'static str {
        match self {
            Self::FirstName => "first_name",
            Self::MiddleName => "middle_name",
            Self::LastName => "last_name",
            Self::Suffix => "suffix",
            Self::Sex => "sex",
            Self::Dob => "dob",
            Self::Phone => "phone",
            Self::Email => "email",
            Self::Street => "street",
            Self::City => "city",
            Self::State => "state",
            Self::Zip => "zip",
        }
    }

    pub(crate) fn is_spoken(self) -> bool {
        matches!(
            self,
            Self::FirstName | Self::MiddleName | Self::LastName | Self::Street | Self::City
        )
    }

    pub(crate) fn is_typed(self) -> bool {
        !matches!(self, Self::Sex | Self::State | Self::Suffix)
    }

    pub(crate) fn is_contact(self) -> bool {
        matches!(
            self,
            Self::Phone | Self::Email | Self::Street | Self::City | Self::State | Self::Zip
        )
    }

    pub(crate) fn has_digits(self) -> bool {
        matches!(self, Self::Dob | Self::Phone | Self::Zip | Self::Street)
    }
}
