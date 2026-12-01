use strsim::osa_distance;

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

pub(crate) fn within_one_edit(x: &str, y: &str) -> bool {
    if !x.is_ascii() || !y.is_ascii() {
        return osa_distance(x, y) <= 1;
    }
    let (short, long) = if x.len() <= y.len() {
        (x.as_bytes(), y.as_bytes())
    } else {
        (y.as_bytes(), x.as_bytes())
    };
    if long.len() - short.len() > 1 {
        return false;
    }
    let Some(first) = short.iter().zip(long).position(|(a, b)| a != b) else {
        return true;
    };
    if short.len() < long.len() {
        return short[first..] == long[first + 1..];
    }
    let (short, long) = (&short[first..], &long[first..]);

    short[1..] == long[1..]
        || short.len() >= 2 && short[0] == long[1] && short[1] == long[0] && short[2..] == long[2..]
}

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

pub(crate) fn sounded(name: &str) -> String {
    name.replace("ph", "f")
        .replace("ck", "k")
        .replace('c', "k")
        .replace('z', "s")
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

pub(crate) fn tokens(value: &str) -> Option<String> {
    let lowered = value.to_lowercase();
    let mut tokens: Vec<&str> = lowered
        .split(|c: char| !c.is_alphanumeric())
        .filter(|token| !token.is_empty())
        .collect();
    tokens.sort_unstable();
    tokens.dedup();

    (!tokens.is_empty()).then(|| tokens.join(" "))
}

pub(crate) fn token_overlap(x: &str, y: &str) -> f64 {
    let (mut left, mut right) = (x.split(' ').peekable(), y.split(' ').peekable());
    let (mut shared, mut total) = (0usize, 0usize);
    while let (Some(a), Some(b)) = (left.peek(), right.peek()) {
        total += 1;
        match a.cmp(b) {
            std::cmp::Ordering::Equal => {
                shared += 1;
                left.next();
                right.next();
            }
            std::cmp::Ordering::Less => {
                left.next();
            }
            std::cmp::Ordering::Greater => {
                right.next();
            }
        }
    }
    total += left.count() + right.count();

    shared as f64 / total.max(1) as f64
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

#[cfg(test)]
mod tests {
    use strsim::osa_distance;

    use super::within_one_edit;

    #[test]
    fn within_one_edit_agrees_with_osa_distance() {
        let alphabet = ["", "a", "b", "é"];
        let mut words = vec![String::new()];
        for _ in 0..5 {
            words = words
                .iter()
                .flat_map(|word| alphabet.iter().map(move |letter| format!("{word}{letter}")))
                .collect();
            words.sort();
            words.dedup();
        }
        for x in &words {
            for y in &words {
                assert_eq!(within_one_edit(x, y), osa_distance(x, y) <= 1, "{x} {y}");
            }
        }
    }
}
