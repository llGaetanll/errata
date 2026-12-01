const STREET_WORDS: [(&str, &str); 12] = [
    ("st", "street"),
    ("ave", "avenue"),
    ("av", "avenue"),
    ("rd", "road"),
    ("dr", "drive"),
    ("ln", "lane"),
    ("ct", "court"),
    ("blvd", "boulevard"),
    ("pl", "place"),
    ("apt", "unit"),
    ("ste", "unit"),
    ("suite", "unit"),
];

pub(crate) fn ocr_digits(value: &str) -> String {
    value
        .chars()
        .map(|c| match c {
            'O' | 'o' | 'D' | 'Q' => '0',
            'l' | 'L' | 'I' | 'i' | '|' => '1',
            'Z' | 'z' => '2',
            'S' | 's' => '5',
            'G' | 'b' => '6',
            'B' => '8',
            other => other,
        })
        .collect()
}

pub(crate) fn digits(value: &str) -> String {
    ocr_digits(value)
        .chars()
        .filter(char::is_ascii_digit)
        .collect()
}

pub(crate) fn name(value: &str) -> Option<String> {
    let name: String = value
        .chars()
        .map(|c| match c {
            '0' => 'o',
            '1' => 'l',
            '5' => 's',
            '8' => 'b',
            other => other.to_ascii_lowercase(),
        })
        .filter(char::is_ascii_lowercase)
        .collect();

    (!name.is_empty()).then_some(name)
}

pub(crate) fn words(value: &str) -> Option<String> {
    let lowered = value.to_lowercase().replace('#', " unit ");
    let words: Vec<&str> = lowered
        .split(|c: char| !c.is_alphanumeric())
        .filter(|word| !word.is_empty())
        .map(|word| {
            STREET_WORDS
                .iter()
                .find(|(short, _)| *short == word)
                .map_or(word, |(_, long)| long)
        })
        .collect();

    (!words.is_empty()).then(|| words.join(" "))
}

pub(crate) fn non_empty(value: String) -> Option<String> {
    (!value.is_empty()).then_some(value)
}

pub(crate) fn category(value: &str) -> Option<String> {
    let words = words(value)?;
    let repaired: Vec<String> = words
        .split(' ')
        .map(|word| {
            if word.chars().any(|c| c.is_ascii_alphabetic()) {
                word.chars()
                    .map(|c| match c {
                        '0' => 'o',
                        '1' => 'l',
                        '5' => 's',
                        '8' => 'b',
                        other => other,
                    })
                    .collect()
            } else {
                word.to_string()
            }
        })
        .collect();

    Some(repaired.join(" "))
}
