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
        Self {
            levels: Field::ALL.map(|field| level(field, a, b)),
        }
    }
}

pub fn level(field: Field, a: &NormalizedRecord, b: &NormalizedRecord) -> Option<u8> {
    match field {
        Field::FirstName if swapped(a, b) => Some(0),
        Field::FirstName => first_name(a, b),
        Field::LastName if swapped(a, b) => Some(0),
        Field::LastName => both(&a.last_name, &b.last_name, |x, y| fuzzy(x, y, 0, 1, 2)),
        Field::MiddleName => both(&a.middle_name, &b.middle_name, |x, y| {
            if x == y {
                0
            } else if (x.len() == 1 || y.len() == 1) && x[..1] == y[..1] {
                1
            } else {
                2
            }
        }),
        Field::Suffix => both(&a.suffix, &b.suffix, |x, y| u8::from(x != y)),
        Field::Sex => both(&a.sex, &b.sex, |x, y| u8::from(x != y)),
        Field::Dob => dob(&a.dob, &b.dob),
        Field::Phone => both(&a.phone, &b.phone, |x, y| match osa_distance(x, y) {
            0 => 0,
            1 => 1,
            _ => 2,
        }),
        Field::Email => both(&a.email, &b.email, |x, y| {
            if x == y {
                0
            } else if x.split('@').next() == y.split('@').next() {
                1
            } else {
                2
            }
        }),
        Field::Street => both(&a.street, &b.street, |x, y| fuzzy(x, y, 0, 1, 2)),
        Field::City => both(&a.city, &b.city, |x, y| u8::from(x != y)),
        Field::Zip => both(&a.zip, &b.zip, |x, y| {
            if x == y {
                0
            } else if x.len() >= 3 && y.len() >= 3 && x[..3] == y[..3] {
                1
            } else {
                2
            }
        }),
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
    a.first_name != a.last_name
        && a.first_name.is_some()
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
    let close = pairs().any(|(x, y)| {
        (x.year == y.year && x.month == y.day && x.day == y.month) || one_digit_edit(x, y)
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
