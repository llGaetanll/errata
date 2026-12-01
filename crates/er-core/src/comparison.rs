use strsim::jaro_winkler;
use strsim::osa_distance;

use crate::Date;
use crate::FIELD_COUNT;
use crate::Field;
use crate::NormalizedRecord;

const FUZZY: f64 = 0.9;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Comparison {
    pub levels: [Option<u8>; FIELD_COUNT],
}

impl Comparison {
    pub fn new(a: &NormalizedRecord, b: &NormalizedRecord) -> Self {
        let mut levels = [None; FIELD_COUNT];
        let mut set = |field: Field, level: Option<u8>| levels[field.index()] = level;

        let mut first = first_name(a, b);
        let mut last = both(&a.last_name, &b.last_name, |x, y| fuzzy(x, y, 0, 1, 2));
        if first != Some(0) && last != Some(0) && swapped(a, b) {
            first = Some(0);
            last = Some(0);
        }
        set(Field::FirstName, first);
        set(Field::LastName, last);
        set(
            Field::MiddleName,
            both(&a.middle_name, &b.middle_name, |x, y| {
                if x == y {
                    0
                } else if (x.len() == 1 || y.len() == 1) && x[..1] == y[..1] {
                    1
                } else {
                    2
                }
            }),
        );
        set(
            Field::Suffix,
            both(&a.suffix, &b.suffix, |x, y| u8::from(x != y)),
        );
        set(Field::Sex, both(&a.sex, &b.sex, |x, y| u8::from(x != y)));
        set(Field::Dob, dob(&a.dob, &b.dob));
        set(
            Field::Phone,
            both(&a.phone, &b.phone, |x, y| match osa_distance(x, y) {
                0 => 0,
                1 => 1,
                _ => 2,
            }),
        );
        set(
            Field::Email,
            both(&a.email, &b.email, |x, y| {
                if x == y {
                    0
                } else if x.split('@').next() == y.split('@').next() {
                    1
                } else {
                    2
                }
            }),
        );
        set(
            Field::Street,
            both(&a.street, &b.street, |x, y| fuzzy(x, y, 0, 1, 2)),
        );
        set(Field::City, both(&a.city, &b.city, |x, y| u8::from(x != y)));
        set(
            Field::Zip,
            both(&a.zip, &b.zip, |x, y| {
                if x == y {
                    0
                } else if x.len() >= 3 && y.len() >= 3 && x[..3] == y[..3] {
                    1
                } else {
                    2
                }
            }),
        );

        Self { levels }
    }
}

fn both<T>(a: &Option<T>, b: &Option<T>, compare: impl Fn(&T, &T) -> u8) -> Option<u8> {
    Some(compare(a.as_ref()?, b.as_ref()?))
}

fn fuzzy(a: &str, b: &str, exact: u8, close: u8, different: u8) -> u8 {
    if a == b {
        exact
    } else if jaro_winkler(a, b) >= FUZZY {
        close
    } else {
        different
    }
}

fn first_name(a: &NormalizedRecord, b: &NormalizedRecord) -> Option<u8> {
    let (x, y) = (a.first_name.as_ref()?, b.first_name.as_ref()?);
    if a.first_name_forms
        .iter()
        .any(|form| b.first_name_forms.contains(form))
    {
        return Some(0);
    }
    if x.len() == 1 || y.len() == 1 {
        return Some(if x[..1] == y[..1] { 2 } else { 3 });
    }
    let close = a.first_name_forms.iter().any(|p| {
        b.first_name_forms
            .iter()
            .any(|q| jaro_winkler(p, q) >= FUZZY)
    });

    Some(if close { 1 } else { 3 })
}

fn swapped(a: &NormalizedRecord, b: &NormalizedRecord) -> bool {
    a.first_name.is_some()
        && a.last_name.is_some()
        && a.first_name == b.last_name
        && a.last_name == b.first_name
}

fn dob(a: &[Date], b: &[Date]) -> Option<u8> {
    if a.is_empty() || b.is_empty() {
        return None;
    }
    let pairs = || a.iter().flat_map(|x| b.iter().map(move |y| (x, y)));
    if pairs().any(|(x, y)| x == y) {
        return Some(0);
    }
    let compact = |date: &Date| format!("{:04}{:02}{:02}", date.year, date.month, date.day);
    let close = pairs().any(|(x, y)| {
        (x.year == y.year && x.month == y.day && x.day == y.month)
            || osa_distance(&compact(x), &compact(y)) == 1
    });
    if close {
        return Some(1);
    }

    Some(if pairs().any(|(x, y)| x.year == y.year) {
        2
    } else {
        3
    })
}
