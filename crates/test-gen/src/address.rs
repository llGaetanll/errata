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

pub(crate) const DIRECTIONALS: [(&str, &str); 8] = [
    ("North", "N"),
    ("South", "S"),
    ("East", "E"),
    ("West", "W"),
    ("Northeast", "NE"),
    ("Northwest", "NW"),
    ("Southeast", "SE"),
    ("Southwest", "SW"),
];

#[derive(Clone, Copy, Debug)]
pub(crate) struct Directional {
    pub(crate) index: usize,
    pub(crate) prefix: bool,
}

#[derive(Clone, Debug)]
pub(crate) struct Address {
    pub(crate) number: u32,
    pub(crate) street: &'static str,
    pub(crate) kind: usize,
    pub(crate) directional: Option<Directional>,
    pub(crate) unit: Option<u32>,
    pub(crate) city: City,
    pub(crate) zip: String,
}

impl Address {
    pub(crate) fn street_line(
        &self,
        abbreviate: bool,
        bare_unit: bool,
        directional: bool,
    ) -> String {
        let (full, short) = STREET_KINDS[self.kind];
        let kind = if abbreviate { short } else { full };
        let unit = match self.unit {
            Some(unit) if bare_unit => format!(" {unit}"),
            Some(unit) if abbreviate => format!(" #{unit}"),
            Some(unit) => format!(" Apt {unit}"),
            None => String::new(),
        };

        let (prefix, suffix) = match self.directional.filter(|_| directional) {
            Some(directional) => {
                let (full, short) = DIRECTIONALS[directional.index];
                let word = if abbreviate { short } else { full };
                if directional.prefix {
                    (format!("{word} "), String::new())
                } else {
                    (String::new(), format!(" {word}"))
                }
            }
            None => (String::new(), String::new()),
        };

        format!(
            "{} {prefix}{} {kind}{suffix}{unit}",
            self.number, self.street
        )
    }
}
