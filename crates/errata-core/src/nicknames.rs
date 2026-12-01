use std::collections::HashMap;

use compact_str::CompactString;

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

    pub(crate) fn forms(&self, name: &str) -> Vec<CompactString> {
        let formal = self.formal.get(name).into_iter().flatten();

        std::iter::once(CompactString::from(name))
            .chain(formal.map(|name| CompactString::from(*name)))
            .collect()
    }
}
