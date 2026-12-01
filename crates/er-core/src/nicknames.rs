use std::collections::HashMap;

pub(crate) struct Nicknames {
    formal: HashMap<&'static str, Vec<&'static str>>,
}

impl Nicknames {
    pub(crate) fn load() -> Self {
        let mut formal: HashMap<&str, Vec<&str>> = HashMap::new();
        for line in include_str!("../data/nicknames.txt").lines() {
            let mut names = line.split_whitespace();
            let Some(name) = names.next() else {
                continue;
            };
            for nickname in names {
                formal.entry(nickname).or_default().push(name);
            }
        }

        Self { formal }
    }

    pub(crate) fn forms(&self, name: &str) -> Vec<String> {
        let formal = self.formal.get(name).into_iter().flatten();

        std::iter::once(name.to_string())
            .chain(formal.map(|name| name.to_string()))
            .collect()
    }
}
