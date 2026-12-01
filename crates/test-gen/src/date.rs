use rand::Rng;

use crate::DateFormat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Date {
    pub(crate) year: u32,
    pub(crate) month: u32,
    pub(crate) day: u32,
}

impl Date {
    pub(crate) fn format(self, format: DateFormat) -> String {
        let Self { year, month, day } = self;
        match format {
            DateFormat::Iso => format!("{year:04}-{month:02}-{day:02}"),
            DateFormat::Us => format!("{month:02}/{day:02}/{year:04}"),
            DateFormat::Eu => format!("{day:02}/{month:02}/{year:04}"),
        }
    }

    pub(crate) fn aged(self, on_new_year: u32) -> Self {
        let age = on_new_year - self.year - u32::from(self.month > 1 || self.day > 1);
        Self {
            year: on_new_year - 1 - age,
            ..self
        }
    }

    pub(crate) fn mistyped(self, year_misread: f64, rng: &mut impl Rng) -> Self {
        if rng.random_bool(year_misread) {
            return self.misread_year(rng);
        }
        for _ in 0..16 {
            let mut digits = [
                self.year / 1000,
                self.year / 100 % 10,
                self.year / 10 % 10,
                self.year % 10,
                self.month / 10,
                self.month % 10,
                self.day / 10,
                self.day % 10,
            ];
            digits[rng.random_range(4..digits.len())] = rng.random_range(0..10);
            let [y1, y2, y3, y4, m1, m2, d1, d2] = digits;
            let candidate = Self {
                year: y1 * 1000 + y2 * 100 + y3 * 10 + y4,
                month: m1 * 10 + m2,
                day: d1 * 10 + d2,
            };
            let valid = (1880..=2030).contains(&candidate.year)
                && (1..=12).contains(&candidate.month)
                && (1..=days_in_month(candidate.year, candidate.month)).contains(&candidate.day);
            if valid && candidate != self {
                return candidate;
            }
        }

        self
    }

    fn misread_year(self, rng: &mut impl Rng) -> Self {
        let gap = if rng.random_bool(0.75) {
            let mut gap = 2;
            while gap < 9 && rng.random_bool(0.5) {
                gap += 1;
            }
            gap
        } else {
            10 * rng.random_range(1..=5)
        };
        let year = if rng.random_bool(0.5) && self.year >= 1880 + gap {
            self.year - gap
        } else {
            self.year + gap
        };
        Self {
            year,
            day: self.day.min(days_in_month(year, self.month)),
            ..self
        }
    }

    pub(crate) fn day_month_swapped(self) -> Self {
        if self.day <= 12 {
            Self {
                month: self.day,
                day: self.month,
                ..self
            }
        } else {
            self
        }
    }
}

pub(crate) fn days_in_month(year: u32, month: u32) -> u32 {
    match month {
        2 if year.is_multiple_of(4) && (!year.is_multiple_of(100) || year.is_multiple_of(400)) => {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
