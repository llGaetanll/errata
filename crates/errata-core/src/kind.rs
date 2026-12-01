use compact_str::CompactString;
use serde::Deserialize;
use strsim::jaro_winkler;

use crate::Date;
use crate::Value;
use crate::nicknames::Nicknames;
use crate::text::category;
use crate::text::digits;
use crate::text::name;
use crate::text::non_empty;
use crate::text::sounded;
use crate::text::token_overlap;
use crate::text::tokens;
use crate::text::within_one_edit;
use crate::text::words;

const FUZZY: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Kind {
    GivenName,
    FamilyName,
    MiddleName,
    Date,
    Phone,
    Email,
    Address,
    Category,
    PostalCode,
    Text,
}

impl Kind {
    pub fn levels(self) -> &'static [&'static str] {
        match self {
            Self::GivenName => &["exact", "fuzzy", "initial", "different"],
            Self::FamilyName | Self::Address => &["exact", "fuzzy", "different"],
            Self::MiddleName => &["exact", "initial", "different"],
            Self::Date => &["exact", "close", "same_year", "different"],
            Self::Phone => &["exact", "close", "different"],
            Self::Email => &["exact", "same_local", "different"],
            Self::Category => &["exact", "different"],
            Self::PostalCode => &["exact", "same_prefix", "different"],
            Self::Text => &["exact", "similar", "related", "different"],
        }
    }

    pub(crate) fn normalize(self, raw: &str, nicknames: &Nicknames) -> Option<Value> {
        match self {
            Self::GivenName => {
                let name = name(raw)?;
                let mut forms = nicknames.forms(&name);
                let read = name.replace("rn", "m");
                if read != name {
                    forms.extend(nicknames.forms(&read));
                }
                for spelled in [&name, &read] {
                    let variant = spelled.replace("ie", "y");
                    if variant != *spelled && !forms.iter().any(|form| *form == variant) {
                        forms.extend(nicknames.forms(&variant));
                    }
                }
                let alike = sounded(&name);
                if alike != name && !forms.iter().any(|form| *form == alike) {
                    forms.extend(nicknames.forms(&alike));
                }
                Some(Value::Name {
                    forms,
                    name: sounded(&read).into(),
                })
            }
            Self::FamilyName => name(raw).map(|name| text(sounded(&name.replace("rn", "m")))),
            Self::MiddleName => name(raw).map(text),
            Self::Date => {
                let readings = Date::readings(raw);
                (!readings.is_empty()).then_some(Value::Dates(readings))
            }
            Self::Phone => {
                let phone = digits(raw);
                let phone = match phone.strip_prefix('1') {
                    Some(rest) if phone.len() == 11 => rest.to_string(),
                    _ => phone,
                };
                (phone.len() >= 7).then(|| text(phone))
            }
            Self::Email => non_empty(raw.to_lowercase()).map(text),
            Self::Address => words(raw).map(text),
            Self::Category => category(raw).map(text),
            Self::PostalCode => non_empty(digits(raw).chars().take(5).collect()).map(text),
            Self::Text => tokens(raw).map(text),
        }
    }

    pub(crate) fn compare(self, a: &Value, b: &Value) -> u8 {
        match (a, b) {
            (Value::Name { forms: x, .. }, Value::Name { forms: y, .. }) => given_name(x, y),
            (Value::Dates(x), Value::Dates(y)) => dates(x, y),
            (Value::Text(x), Value::Text(y)) => self.compare_text(x, y),
            _ => (self.levels().len() - 1) as u8,
        }
    }

    fn compare_text(self, x: &str, y: &str) -> u8 {
        match self {
            Self::FamilyName | Self::Address => {
                if x == y {
                    0
                } else if similar(x, y) && (self == Self::FamilyName || jaro_winkler(x, y) >= FUZZY)
                {
                    1
                } else {
                    2
                }
            }
            Self::MiddleName => {
                if x == y {
                    0
                } else if (x.len() == 1 || y.len() == 1) && x[..1] == y[..1] {
                    1
                } else {
                    2
                }
            }
            Self::Phone => {
                if x == y {
                    0
                } else if within_one_edit(x, y) {
                    1
                } else {
                    2
                }
            }
            Self::Email => {
                if x == y {
                    0
                } else if x.split('@').next() == y.split('@').next() {
                    1
                } else {
                    2
                }
            }
            Self::PostalCode => {
                if x == y {
                    0
                } else if x.len() >= 3 && y.len() >= 3 && x[..3] == y[..3] {
                    1
                } else {
                    2
                }
            }
            Self::Text => {
                let overlap = token_overlap(x, y);
                if x == y {
                    0
                } else if overlap >= 0.6 {
                    1
                } else if overlap >= 0.3 {
                    2
                } else {
                    3
                }
            }
            Self::Category | Self::GivenName | Self::Date => u8::from(x != y),
        }
    }
}

fn text(value: String) -> Value {
    Value::Text(CompactString::from(value.as_str()))
}

fn given_name(x: &[CompactString], y: &[CompactString]) -> u8 {
    if x.iter().any(|form| y.contains(form)) {
        return 0;
    }
    let (a, b) = (&x[0], &y[0]);
    if a.len() == 1 || b.len() == 1 {
        return if a[..1] == b[..1] { 2 } else { 3 };
    }
    let close = x.iter().any(|p| y.iter().any(|q| similar(p, q)));

    if close { 1 } else { 3 }
}

pub(crate) fn similar(x: &str, y: &str) -> bool {
    shares_enough_letters(x, y)
        && (x.len().min(y.len()) >= 4 && within_one_edit(x, y) || jaro_winkler(x, y) >= FUZZY)
}

fn shares_enough_letters(x: &str, y: &str) -> bool {
    if !x.is_ascii() || !y.is_ascii() {
        return true;
    }
    let mut counts = [0u16; 128];
    for byte in x.bytes() {
        counts[usize::from(byte)] += 1;
    }
    let mut common = 0;
    for byte in y.bytes() {
        let count = &mut counts[usize::from(byte)];
        if *count > 0 {
            *count -= 1;
            common += 1;
        }
    }
    let shared = common as f64 / x.len() as f64 + common as f64 / y.len() as f64;

    shared >= 1.5 - 1e-9 || common + 1 >= x.len().max(y.len())
}

fn dates(a: &[Date], b: &[Date]) -> u8 {
    let pairs = || a.iter().flat_map(|x| b.iter().map(move |y| (x, y)));
    if pairs().any(|(x, y)| x == y) {
        return 0;
    }
    let close = pairs().any(|(x, y)| {
        (x.year == y.year && x.month == y.day && x.day == y.month) || one_digit_edit(x, y)
    });
    if close {
        return 1;
    }

    if pairs().any(|(x, y)| x.year == y.year) {
        2
    } else {
        3
    }
}

fn one_digit_edit(a: &Date, b: &Date) -> bool {
    let (a, b) = (date_digits(a), date_digits(b));
    let differing: Vec<usize> = (0..a.len()).filter(|&index| a[index] != b[index]).collect();

    match differing.as_slice() {
        [_] => true,
        [first, second] => {
            *second == first + 1 && a[*first] == b[*second] && a[*second] == b[*first]
        }
        _ => false,
    }
}

fn date_digits(date: &Date) -> [u32; 8] {
    let mut digits = [0; 8];
    let value = date.year * 10_000 + date.month * 100 + date.day;
    for (index, digit) in digits.iter_mut().rev().enumerate() {
        *digit = value / 10_u32.pow(index as u32) % 10;
    }

    digits
}
