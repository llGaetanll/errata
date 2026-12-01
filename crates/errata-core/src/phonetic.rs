pub(crate) fn soundex(name: &str) -> String {
    let code = |c: char| match c {
        'b' | 'f' | 'p' | 'v' => Some('1'),
        'c' | 'g' | 'j' | 'k' | 'q' | 's' | 'x' | 'z' => Some('2'),
        'd' | 't' => Some('3'),
        'l' => Some('4'),
        'm' | 'n' => Some('5'),
        'r' => Some('6'),
        _ => None,
    };
    let mut chars = name.chars().filter(char::is_ascii_lowercase);
    let Some(first) = chars.next() else {
        return String::new();
    };

    let mut out = first.to_ascii_uppercase().to_string();
    let mut previous = code(first);
    for c in chars {
        let current = code(c);
        if current.is_some() && current != previous {
            out.extend(current);
            if out.len() == 4 {
                break;
            }
        }
        if !matches!(c, 'h' | 'w') {
            previous = current;
        }
    }
    while out.len() < 4 {
        out.push('0');
    }

    out
}
