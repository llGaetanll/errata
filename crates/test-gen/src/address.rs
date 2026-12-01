use crate::city::City;

pub(crate) const STREET_KINDS: [(&str, &str); 9] = [
    ("Street", "St"),
    ("Avenue", "Ave"),
    ("Road", "Rd"),
    ("Drive", "Dr"),
    ("Lane", "Ln"),
    ("Court", "Ct"),
    ("Boulevard", "Blvd"),
    ("Way", "Way"),
    ("Place", "Pl"),
];

#[derive(Clone, Debug)]
pub(crate) struct Address {
    pub(crate) number: u32,
    pub(crate) street: &'static str,
    pub(crate) kind: usize,
    pub(crate) unit: Option<u32>,
    pub(crate) city: City,
    pub(crate) zip: String,
}

impl Address {
    pub(crate) fn street_line(&self, abbreviate: bool, bare_unit: bool) -> String {
        let (full, short) = STREET_KINDS[self.kind];
        let kind = if abbreviate { short } else { full };
        let unit = match self.unit {
            Some(unit) if bare_unit => format!(" {unit}"),
            Some(unit) if abbreviate => format!(" #{unit}"),
            Some(unit) => format!(" Apt {unit}"),
            None => String::new(),
        };

        format!("{} {} {kind}{unit}", self.number, self.street)
    }
}
