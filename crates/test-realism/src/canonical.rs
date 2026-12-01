pub const FIELDS: [&str; 11] = [
    "first_name",
    "middle_name",
    "last_name",
    "suffix",
    "sex",
    "birth_year",
    "phone",
    "street",
    "city",
    "state",
    "zip",
];

const STREET_WORDS: [(&str, &str); 14] = [
    ("street", "st"),
    ("avenue", "ave"),
    ("av", "ave"),
    ("road", "rd"),
    ("drive", "dr"),
    ("lane", "ln"),
    ("court", "ct"),
    ("boulevard", "blvd"),
    ("place", "pl"),
    ("circle", "cir"),
    ("apartment", "unit"),
    ("apt", "unit"),
    ("suite", "unit"),
    ("ste", "unit"),
];

pub fn canonical(field: &str, raw: &str) -> Option<String> {
    let raw = raw.trim();
    if raw.is_empty() {
        return None;
    }
    let value = match field {
        "first_name" | "middle_name" | "last_name" | "suffix" | "city" | "state" => raw
            .chars()
            .filter(|c| c.is_alphabetic())
            .flat_map(char::to_lowercase)
            .collect(),
        "sex" => raw
            .chars()
            .next()
            .map(|c| c.to_ascii_lowercase().to_string())
            .unwrap_or_default(),
        "birth_year" => birth_year(raw)?,
        "phone" => {
            let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
            let digits = match digits.strip_prefix('1') {
                Some(rest) if digits.len() == 11 => rest.to_string(),
                _ => digits,
            };
            if digits.len() < 7 {
                return None;
            }
            digits
        }
        "street" => street(raw),
        "zip" => raw.chars().filter(char::is_ascii_digit).take(5).collect(),
        _ => raw.to_lowercase(),
    };

    (!value.is_empty()).then_some(value)
}

pub fn source_value<'a>(
    field: &str,
    fields: &'a std::collections::BTreeMap<String, String>,
) -> Option<&'a str> {
    match field {
        "birth_year" => fields
            .get("birth_year")
            .or_else(|| fields.get("dob"))
            .map(String::as_str),
        _ => fields.get(field).map(String::as_str),
    }
}

fn birth_year(raw: &str) -> Option<String> {
    raw.split(|c: char| !c.is_ascii_digit())
        .filter(|part| part.len() == 4)
        .filter_map(|part| part.parse::<u32>().ok())
        .find(|year| (1880..=2030).contains(year))
        .map(|year| year.to_string())
}

fn street(raw: &str) -> String {
    let lowered = raw.to_lowercase().replace('#', " unit ");
    lowered
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            STREET_WORDS
                .iter()
                .find(|(long, _)| *long == word)
                .map_or(word, |(_, short)| short)
        })
        .collect::<Vec<_>>()
        .join(" ")
}
