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
