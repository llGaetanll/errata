use serde::Deserialize;

use crate::Value;
use crate::phonetic::soundex;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Transform {
    #[default]
    Exact,
    Soundex,
    Year,
    LocalPart,
    Halves,
    Tokens,
}

impl Transform {
    pub(crate) fn apply(self, value: &Value) -> Vec<String> {
        match (self, value) {
            (Self::Exact, Value::Name { forms, .. }) => {
                forms.iter().map(|form| form.to_string()).collect()
            }
            (Self::Exact, Value::Text(text)) => vec![text.to_string()],
            (Self::Exact, Value::Dates(dates)) => dates
                .iter()
                .map(|date| format!("{:04}{:02}{:02}", date.year, date.month, date.day))
                .collect(),
            (Self::Soundex, Value::Name { forms, .. }) => {
                forms.iter().map(|form| soundex(form)).collect()
            }
            (Self::Soundex, Value::Text(text)) => vec![soundex(text)],
            (Self::Year, Value::Dates(dates)) => {
                dates.iter().map(|date| date.year.to_string()).collect()
            }
            (Self::LocalPart, Value::Text(text)) => text
                .split_once('@')
                .map(|(local, _)| vec![local.to_string()])
                .unwrap_or_default(),
            (Self::Halves, Value::Text(text)) => {
                let middle = text.len() / 2;
                vec![
                    format!("<{}", &text[..middle]),
                    format!(">{}", &text[middle..]),
                ]
            }
            (Self::Tokens, Value::Text(text)) => text
                .split(' ')
                .filter(|token| token.len() >= 3 || token.chars().any(|c| c.is_ascii_digit()))
                .map(|token| format!("~{token}"))
                .collect(),
            _ => Vec::new(),
        }
    }
}
