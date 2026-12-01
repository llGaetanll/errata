use rand::Rng;

use crate::Field;
use crate::NoiseConfig;

const OCR: [(&str, &str); 12] = [
    ("0", "O"),
    ("O", "0"),
    ("1", "l"),
    ("l", "1"),
    ("I", "l"),
    ("5", "S"),
    ("S", "5"),
    ("8", "B"),
    ("B", "8"),
    ("rn", "m"),
    ("m", "rn"),
    ("cl", "d"),
];

const PHONETIC: [(&str, &str); 20] = [
    ("ph", "f"),
    ("f", "ph"),
    ("ck", "k"),
    ("c", "k"),
    ("k", "c"),
    ("ie", "y"),
    ("y", "ie"),
    ("ey", "y"),
    ("ei", "ie"),
    ("ie", "ei"),
    ("ou", "ow"),
    ("ai", "ay"),
    ("ll", "l"),
    ("l", "ll"),
    ("tt", "t"),
    ("nn", "n"),
    ("ss", "s"),
    ("s", "z"),
    ("z", "s"),
    ("th", "t"),
];

pub(crate) fn corrupt(
    field: Field,
    value: String,
    noise: &NoiseConfig,
    rng: &mut impl Rng,
) -> String {
    let mut value = value;
    if field.is_spoken() && rng.random_bool(noise.phonetic) {
        value = phonetic(&value, rng);
    }
    if field.is_typed() && rng.random_bool(noise.typo) {
        value = typo(&value, rng);
    }
    if field != Field::Sex && rng.random_bool(noise.ocr) {
        value = replace_one(&value, &OCR, rng);
    }
    if field.has_digits() && rng.random_bool(noise.digit_transpose) {
        value = transpose_digits(&value, rng);
    }

    value
}

pub(crate) fn initial(name: &str) -> String {
    name.chars().next().map(String::from).unwrap_or_default()
}

pub(crate) fn typo(value: &str, rng: &mut impl Rng) -> String {
    let chars: Vec<char> = value.chars().collect();
    let positions: Vec<usize> = chars
        .iter()
        .enumerate()
        .filter(|(_, c)| c.is_alphanumeric())
        .map(|(index, _)| index)
        .collect();
    if positions.is_empty() {
        return value.to_string();
    }

    for _ in 0..8 {
        let candidate = edit(&chars, &positions, rng);
        if candidate != value {
            return candidate;
        }
    }

    value.to_string()
}

fn edit(chars: &[char], positions: &[usize], rng: &mut impl Rng) -> String {
    let mut out = chars.to_vec();
    let at = positions[rng.random_range(0..positions.len())];
    match rng.random_range(0..4) {
        1 => out.insert(at, similar(chars[at], rng)),
        2 if positions.len() > 1 => {
            out.remove(at);
        }
        3 if at + 1 < chars.len() => out.swap(at, at + 1),
        _ => out[at] = similar(chars[at], rng),
    }

    out.into_iter().collect()
}

fn similar(c: char, rng: &mut impl Rng) -> char {
    if c.is_ascii_digit() {
        return char::from(b'0' + rng.random_range(0..10u8));
    }
    let letter = char::from(b'a' + rng.random_range(0..26u8));

    if c.is_uppercase() {
        letter.to_ascii_uppercase()
    } else {
        letter
    }
}

fn phonetic(value: &str, rng: &mut impl Rng) -> String {
    if !value.is_ascii() {
        return value.to_string();
    }
    let capitalized = value.starts_with(|c: char| c.is_ascii_uppercase());
    let replaced = replace_one(&value.to_ascii_lowercase(), &PHONETIC, rng);
    if replaced == value.to_ascii_lowercase() {
        return value.to_string();
    }
    let lower_tail = value.chars().skip(1).all(|c| !c.is_ascii_uppercase());

    match (capitalized, lower_tail) {
        (true, true) => capitalize(&replaced),
        (true, false) => replaced.to_ascii_uppercase(),
        _ => replaced,
    }
}

fn capitalize(value: &str) -> String {
    let mut chars = value.chars();
    match chars.next() {
        Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
        None => String::new(),
    }
}

fn replace_one(value: &str, rules: &[(&str, &str)], rng: &mut impl Rng) -> String {
    let matches: Vec<(usize, &str, &str)> = rules
        .iter()
        .flat_map(|(from, to)| {
            value
                .match_indices(from)
                .map(move |(at, _)| (at, *from, *to))
        })
        .collect();
    if matches.is_empty() {
        return value.to_string();
    }
    let (at, from, to) = matches[rng.random_range(0..matches.len())];

    format!("{}{to}{}", &value[..at], &value[at + from.len()..])
}

pub(crate) fn mistyped_digit(value: &str, rng: &mut impl Rng) -> String {
    let mut chars: Vec<char> = value.chars().collect();
    let digits: Vec<usize> = chars
        .iter()
        .enumerate()
        .filter(|(_, c)| c.is_ascii_digit())
        .map(|(index, _)| index)
        .collect();
    if digits.is_empty() {
        return value.to_string();
    }
    let at = digits[rng.random_range(0..digits.len())];
    let offset = rng.random_range(1..10u8);
    let digit = chars[at] as u8 - b'0';
    chars[at] = char::from(b'0' + (digit + offset) % 10);

    chars.into_iter().collect()
}

fn transpose_digits(value: &str, rng: &mut impl Rng) -> String {
    let mut chars: Vec<char> = value.chars().collect();
    let pairs: Vec<usize> = chars
        .windows(2)
        .enumerate()
        .filter(|(_, pair)| {
            pair[0].is_ascii_digit() && pair[1].is_ascii_digit() && pair[0] != pair[1]
        })
        .map(|(index, _)| index)
        .collect();
    if pairs.is_empty() {
        return value.to_string();
    }
    let at = pairs[rng.random_range(0..pairs.len())];
    chars.swap(at, at + 1);

    chars.into_iter().collect()
}
