use api_common::RecordId;

use crate::Date;
use crate::Field;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct NormalizedRecord {
    pub id: RecordId,
    pub first_name: Option<String>,
    pub first_name_forms: Vec<String>,
    pub middle_name: Option<String>,
    pub last_name: Option<String>,
    pub suffix: Option<String>,
    pub sex: Option<char>,
    pub dob: Vec<Date>,
    pub phone: Option<String>,
    pub email: Option<String>,
    pub street: Option<String>,
    pub city: Option<String>,
    pub state: Option<String>,
    pub zip: Option<String>,
}

impl NormalizedRecord {
    pub fn text(&self, field: Field) -> Option<&str> {
        match field {
            Field::FirstName => self.first_name.as_deref(),
            Field::MiddleName => self.middle_name.as_deref(),
            Field::LastName => self.last_name.as_deref(),
            Field::Suffix => self.suffix.as_deref(),
            Field::Phone => self.phone.as_deref(),
            Field::Email => self.email.as_deref(),
            Field::Street => self.street.as_deref(),
            Field::City => self.city.as_deref(),
            Field::Zip => self.zip.as_deref(),
            Field::Sex | Field::Dob => None,
        }
    }
}
