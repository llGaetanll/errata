use rand::Rng;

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
