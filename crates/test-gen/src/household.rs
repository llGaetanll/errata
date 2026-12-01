use crate::address::Address;
use crate::history::History;
use crate::person::Person;

pub(crate) struct Household {
    pub(crate) addresses: History<Address>,
    pub(crate) landlines: History<String>,
    pub(crate) members: Vec<Person>,
}
