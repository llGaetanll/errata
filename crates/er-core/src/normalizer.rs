use std::collections::HashMap;

use api_common::Record;

use crate::Date;
use crate::NormalizedRecord;
use crate::text::digits;
use crate::text::name;
use crate::text::non_empty;
use crate::text::words;

pub struct Normalizer {
    formal_names: HashMap<&'static str, Vec<&'static str>>,
}

impl Normalizer {
    pub fn new() -> Self {
        let mut formal_names: HashMap<&str, Vec<&str>> = HashMap::new();
        for line in include_str!("../data/nicknames.txt").lines() {
            let mut names = line.split_whitespace();
            let Some(formal) = names.next() else {
                continue;
            };
            for nickname in names {
                formal_names.entry(nickname).or_default().push(formal);
            }
        }

        Self { formal_names }
    }

    pub fn normalize(&self, record: &Record) -> NormalizedRecord {
        let field = |key: &str| {
            record
                .field(key)
                .map(str::trim)
                .filter(|value| !value.is_empty())
        };
        let first_name = field("first_name").and_then(name);
        let first_name_forms = first_name
            .iter()
            .flat_map(|first| {
                let formal = self.formal_names.get(first.as_str()).into_iter().flatten();
                std::iter::once(first.clone()).chain(formal.map(|formal| formal.to_string()))
            })
            .collect();
        let phone = field("phone").map(digits).and_then(|phone| {
            let phone = match phone.strip_prefix('1') {
                Some(rest) if phone.len() == 11 => rest.to_string(),
                _ => phone,
            };
            (phone.len() >= 7).then_some(phone)
        });

        NormalizedRecord {
            id: record.id,
            first_name,
            first_name_forms,
            middle_name: field("middle_name").and_then(name),
            last_name: field("last_name").and_then(name),
            suffix: field("suffix").and_then(name),
            sex: field("sex")
                .and_then(|sex| sex.chars().next())
                .map(|sex| sex.to_ascii_uppercase())
                .filter(|sex| matches!(sex, 'F' | 'M')),
            dob: field("dob").map(Date::readings).unwrap_or_default(),
            phone,
            email: field("email").map(str::to_lowercase).and_then(non_empty),
            street: field("street").and_then(words),
            city: field("city").and_then(words),
            state: field("state").map(str::to_uppercase).and_then(non_empty),
            zip: field("zip")
                .map(digits)
                .map(|zip| zip.chars().take(5).collect())
                .and_then(non_empty),
        }
    }
}

impl Default for Normalizer {
    fn default() -> Self {
        Self::new()
    }
}
