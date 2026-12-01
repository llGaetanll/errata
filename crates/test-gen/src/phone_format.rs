use serde::Deserialize;

#[derive(Clone, Copy, Debug, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum PhoneFormat {
    Digits,
    Dashed,
    Parens,
}

impl PhoneFormat {
    pub(crate) fn format(self, digits: &str) -> String {
        let (area, rest) = digits.split_at(3.min(digits.len()));
        let (exchange, line) = rest.split_at(3.min(rest.len()));
        match self {
            Self::Digits => digits.to_string(),
            Self::Dashed => format!("{area}-{exchange}-{line}"),
            Self::Parens => format!("({area}) {exchange}-{line}"),
        }
    }
}
