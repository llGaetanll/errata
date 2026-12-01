use api_common::RecordId;

use crate::Date;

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
