use crate::date::Date;
use crate::history::History;
use crate::sex::Sex;

pub(crate) struct Person {
    pub(crate) first_name: &'static str,
    pub(crate) middle_name: Option<&'static str>,
    pub(crate) suffix: Option<&'static str>,
    pub(crate) sex: Sex,
    pub(crate) dob: Date,
    pub(crate) death: Option<u32>,
    pub(crate) surnames: History<&'static str>,
    pub(crate) phones: History<String>,
    pub(crate) email: Option<String>,
    pub(crate) uses_landline: bool,
    pub(crate) seed: u64,
}
