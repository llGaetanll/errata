use crate::text::ocr_digits;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Date {
    pub year: u32,
    pub month: u32,
    pub day: u32,
}

impl Date {
    pub fn new(year: u32, month: u32, day: u32) -> Option<Self> {
        let valid = (1..=12).contains(&month) && (1..=days_in_month(year, month)).contains(&day);

        valid.then_some(Self { year, month, day })
    }

    pub fn readings(value: &str) -> Vec<Self> {
        let cleaned = ocr_digits(value);
        let parts: Vec<&str> = cleaned
            .split(|c: char| !c.is_ascii_digit())
            .filter(|part| !part.is_empty())
            .collect();
        let number = |part: &str| part.parse::<u32>().ok();

        let mut readings = match parts.as_slice() {
            [year, month, day] if year.len() == 4 => {
                vec![(number(year), number(month), number(day))]
            }
            [first, second, year] if year.len() == 4 => vec![
                (number(year), number(first), number(second)),
                (number(year), number(second), number(first)),
            ],
            [compact] if compact.len() == 8 => vec![(
                number(&compact[..4]),
                number(&compact[4..6]),
                number(&compact[6..]),
            )],
            _ => Vec::new(),
        }
        .into_iter()
        .filter_map(|(year, month, day)| Self::new(year?, month?, day?))
        .collect::<Vec<_>>();
        readings.dedup();

        readings
    }
}

fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
